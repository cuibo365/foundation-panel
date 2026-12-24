//! 「上次真正下发的完整实例配置」快照：`data\instance-base.json`。
//!
//! 为什么需要它：退出登录会 `remove_network_instance`，core 顺手把
//! `data\easytier\<instance_id>.toml` 一起删掉；而重新登录只按 `data.json` 里
//! 那 7 个字段重建配置 —— `[[proxy_network]]`（网络调试里的子网代理）、
//! `listeners`、`mtu`、端口转发这些只在「远程管理」里改过的字段就全没了。
//!
//! core 的实例配置只有一份权威副本（删实例即消失），而客户端**没有**
//! TOML → NetworkConfig 的反向能力（不链接 easytier，proto 里也没有这个
//! RPC，见 `lib.rs` 的 `generate_network_config`），所以只能趁
//! `run_network_instance` 成功时，把那份结构化配置原样存一份下来。
//!
//! 写入点只有一处：每次 run 成功后（`backend.ts` 的 `runNetworkInstance`）。
//! 读取点只有一处：建网前（`remote_client.ts` 的 `applyDirectNetwork`）。
//! 两边都在前端，因为配置在 JS 侧就是 JSON —— 这边只负责原子落盘。

use std::path::PathBuf;

/// `data\instance-base.json` 的路径。拿不到 exe 路径时返回 `None`
/// （读 → `None`，写 → 报错由前端忽略，不能因为存不了快照影响建网）。
fn path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join("data").join("instance-base.json"))
}

/// 落盘一次配置快照。envelope 由前端拼：`{ version, saved_at, config }`。
///
/// 这里只保证「是合法 JSON + 原子写」，不解释字段语义：结构属于 proto，
/// 客户端多解释一份只会和 core 漂移。
#[tauri::command]
pub fn save_instance_base(json: String) -> Result<(), String> {
    // 先校验 JSON：写进去一份解析不了的文本，等于下次登录静默丢配置。
    serde_json::from_str::<serde_json::Value>(&json)
        .map_err(|e| format!("配置快照不是合法 JSON: {e}"))?;
    let Some(path) = path() else {
        return Err("无法定位程序目录".to_string());
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    // 临时文件 + rename：中途失败不会留下半截 JSON（那会被当成损坏丢掉）。
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// 读上次的快照原文。不存在 / 读失败一律 `None`：它是缓存，最坏退化成
/// 「按表单重建」，不能挡住登录。
#[tauri::command]
pub fn load_instance_base() -> Option<String> {
    let path = path()?;
    std::fs::read_to_string(path).ok()
}
