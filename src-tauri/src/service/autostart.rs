//! Windows 开机自启动（原版 modules/settings.py 的
//! get_launch_when_system_starts / set_launch_when_system_starts）。
//!
//! 沿用 winget.rs 的 `reg.exe` 方案，不新增依赖：
//! 写入 HKCU\...\Run 的 "Blender Launcher" = 当前 exe 路径，无需管理员权限。
//! 原版用 winreg 包，行为等价；本项目保持只用标准库 + 系统自带 reg.exe。
//! 非 Windows 平台为 no-op。

/// 原版写死的 Run 项名称；保持一致，升级后不会留下两条自启动项。
const RUN_VALUE_NAME: &str = "Blender Launcher";
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// 当前 exe 的绝对路径，带引号（路径含空格时 reg.exe 与资源管理器都需要）。
fn current_exe_quoted() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let path = exe.to_string_lossy();
    // 原版写的是 sys.executable 原样（PyInstaller 打包后是 exe 绝对路径）。
    // 这里额外加引号，等价于资源管理器里「新建快捷方式」的写法。
    if path.starts_with('"') && path.ends_with('"') {
        Ok(path.into_owned())
    } else {
        Ok(format!("\"{path}\""))
    }
}

/// 同步设置里的 launch_on_startup 到注册表。
pub fn apply(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            let value = current_exe_quoted()?;
            let output = std::process::Command::new("reg")
                .args(["add", RUN_KEY, "/v", RUN_VALUE_NAME, "/t", "REG_SZ", "/d", &value, "/f"])
                .output()
                .map_err(|err| err.to_string())?;
            if !output.status.success() {
                return Err(format!(
                    "reg add {RUN_VALUE_NAME} failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
        } else {
            // 值不存在时 reg delete 返回非 0，视为已关闭。
            let _ = std::process::Command::new("reg")
                .args(["delete", RUN_KEY, "/v", RUN_VALUE_NAME, "/f"])
                .output();
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enabled, RUN_KEY, RUN_VALUE_NAME);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_path_is_stable() {
        // 只验证辅助逻辑，不碰真实注册表。
        let path = std::env::current_exe().unwrap();
        let expected = format!("\"{}\"", path.to_string_lossy());
        assert_eq!(current_exe_quoted().unwrap(), expected);
    }
}
