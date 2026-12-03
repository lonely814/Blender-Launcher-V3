//! 网络背景图：把 t.alcy.cc 的随机壁纸抓到缓存目录，交给前端显示。
//!
//! 不让 WebView 直接请求有两个原因：
//! 1. 应用自己的代理设置只作用于 reqwest，WebView 不走它；
//! 2. 缓存文件走 Tauri 内置 `asset://`，不需要再开自定义 scheme。
//!
//! 30 秒轮换由前端定时器驱动（每 30 秒调一次本命令），后端只做「距上次
//! 抓取不足 30 秒就直接复用缓存」的节流，避免多窗口/重复挂载把接口打爆。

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

/// 抓一张新背景并返回可直接用于 CSS 的 data URL。
/// 不走 `asset://`：Tauri 2 的 asset 协议默认受限，缓存目录未必在 scope 里。
#[tauri::command]
pub async fn get_network_background(
    state: State<'_, AppState>,
    cache_state: State<'_, CacheState>,
) -> Result<String, String> {
    let path = cache_path();
    let fresh = {
        let guard = cache_state.fetched_at.lock().unwrap();
        guard.is_some_and(|at| at.elapsed() < ROTATE_INTERVAL)
    };
    if fresh && path.is_file() {
        let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
        return Ok(format!("data:image/webp;base64,{}", base64_encode(&bytes)));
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

    Ok(format!("data:image/webp;base64,{}", base64_encode(&bytes)))
}

/// 标准 base64：手写避免为一张壁纸引入 base64 依赖。
fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let triple = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | bytes[i + 2] as u32;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        out.push(TABLE[(triple & 63) as usize] as char);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let triple = (bytes[i] as u32) << 16;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        out.push_str("==");
    } else if rem == 2 {
        let triple = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}
