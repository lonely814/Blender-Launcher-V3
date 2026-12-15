//! 网络背景图：把 t.alcy.cc 的随机壁纸抓到缓存目录，交给前端显示。
//!
//! 不让 WebView 直接请求有两个原因：
//! 1. 应用自己的代理设置只作用于 reqwest，WebView 不走它；
//! 2. 抓下来的图可以直接作为原始字节交给前端（blob URL），
//!    不需要为缓存目录开放 asset 协议 scope。
//!
//! 30 秒轮换由前端定时器驱动（每 30 秒调一次本命令），后端只做「距上次
//! 抓取不足 25 秒就直接复用缓存」的节流，避免多窗口/重复挂载把接口打爆。

use crate::service::http::build_client;
use crate::service::settings;
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{State};

const BACKGROUND_URL: &str = "https://t.alcy.cc/ycy";
/// 比前端 30 秒定时器略短：避免定时器刚好落在 30.000s 时命中节流、
/// 导致实际 60 秒才换图。
const ROTATE_INTERVAL: Duration = Duration::from_secs(25);
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_BYTES: usize = 12 * 1024 * 1024;
const CACHE_FILE: &str = "network-background.webp";

/// 进程内节流状态。只在内存里，重启自然失效（也正好符合「重启轮换」）。
pub struct CacheState {
    pub fetched_at: Mutex<Option<Instant>>,
}

impl Default for CacheState {
    fn default() -> Self {
        Self {
            fetched_at: Mutex::new(None),
        }
    }
}

fn cache_path() -> PathBuf {
    settings::cache_root().join(CACHE_FILE)
}

/// 读出壁纸原图并作为**原始字节**返回。
///
/// 之前返回 `data:image/webp;base64,...`：1.0 MB 的图要膨胀成 1.37 MB 字符串，
/// 再经 JSON 转义过 IPC，每 30 秒重复一次。Tauri 的 `Response` 走原始字节通道，
/// 前端拿到 `ArrayBuffer` 直接 `URL.createObjectURL`，不编码、不转义。
#[tauri::command]
pub async fn get_network_background(
    state: State<'_, AppState>,
    cache_state: State<'_, CacheState>,
) -> Result<tauri::ipc::Response, String> {
    let path = cache_path();
    let fresh = {
        let guard = cache_state.fetched_at.lock().unwrap();
        guard.is_some_and(|at| at.elapsed() < ROTATE_INTERVAL)
    };
    if fresh && path.is_file() {
        let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
        return Ok(tauri::ipc::Response::new(bytes));
    }

    let proxy = { state.settings.lock().unwrap().proxy.clone() };
    let client =
        build_client(&proxy, "blender-launcher-v3", FETCH_TIMEOUT).map_err(|err| err.to_string())?;
    let response = client
        .get(BACKGROUND_URL)
        .send()
        .await
        .map_err(|err| err.to_string())?
        .error_for_status()
        .map_err(|err| err.to_string())?;
    let bytes = response.bytes().await.map_err(|err| err.to_string())?;
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(format!("Unexpected background size: {} bytes", bytes.len()));
    }

    let parent = path.parent().ok_or("Invalid cache path")?;
    std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let tmp = parent.join(format!("{CACHE_FILE}.tmp"));
    std::fs::write(&tmp, &bytes).map_err(|err| err.to_string())?;
    if let Err(err) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    *cache_state.fetched_at.lock().unwrap() = Some(Instant::now());

    Ok(tauri::ipc::Response::new(bytes.to_vec()))
}
