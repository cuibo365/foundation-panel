//! `Moonlight.ini` 的定位、解析与最小写入。
//!
//! 为什么单独成模块：配对态判定不能只看 Sunshine 的 `/api/clients/list`
//! （它只返回 `name` / `uuid` / `enabled`，没有证书，而 `name` 是自由文本标签，
//! `uuid` 每次重新配对都会换新）。真正精确的身份在 ini 里：
//!
//! ```text
//! [General]
//! certificate="@ByteArray(-----BEGIN CERTIFICATE-----\n...)"   ← 本机客户端证书
//! key="@ByteArray(-----BEGIN PRIVATE KEY-----\n...)"           ← 本机私钥
//! uniqueid=f3a8a0904c23ead3                                     ← 本机客户端 ID
//!
//! [hosts]
//! 2\uuid=D580E8B6-...                                          ← 服务端 uniqueid
//! 2\localaddress=10.144.1.3
//! 2\srvcert=@ByteArray(-----BEGIN CERTIFICATE-----\n...)
//! ```
//!
//! 用 `[General] certificate` + `key` 就能向对端做一次真实的 mTLS 请求
//! （见 [`super::probe`]），那是唯一能同时证明「对端认我这张证书」的判据。
//!
//! 格式细节（都是实测出来的）：
//!
//! - 便携版落在 `<Moonlight.exe 同级>\Moonlight Game Streaming Project\Moonlight.ini`，
//!   QSettings 的通用格式，Windows 下是 **CRLF**。
//! - `@ByteArray(...)` 里没有真实换行：PEM 的 `\n` 被转义成**字面两个字符**
//!   （反斜杠 + n），所以一条记录永远只占一行，按行扫足够。
//! - 含 `=` 以外特殊字符时 QSettings 会给整个值加双引号（`[General]` 那两个就带），
//!   也可能不带（实测 `srvcert` 不带），所以读的时候要剥可选引号。
//!
//! 注意：[`upsert_host_cert`] 与若干字段是给「自研握手」准备的（配对成功后
//! 由我们自己把 `srvcert` 写进 ini），主流程暂时还没走到那条路径。
#![allow(dead_code)]

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// 空证书的内文长度：`-----BEGIN CERTIFICATE-----\n-----END CERTIFICATE-----\n`
/// 剥掉 `@ByteArray(...)` 包装后正好 56 个字符（`\n` 按字面两字符算）。
///
/// **口径警告**：这个值是「不含包装」的转义长度。Moonlight 真实落盘时 srvcert
/// 一律带 `@ByteArray(...)` 包装（12 字符），带包装的空壳实际长 68 —— 比较前
/// 必须先用 [`strip_byte_array`] 剥包装，否则 68 > 56 会把空壳误判成真证书。
///
/// 超过它就说明里面真有 base64。用长度而不是「是否为空」，是因为 Moonlight
/// 在还没拿到服务端证书时写的是这对 BEGIN/END 标记之间的空壳，不是空串。
pub const EMPTY_CERT_LEN: usize = 56;

/// 剥掉 QSettings 的 `@ByteArray(...)` 包装（若有），返回内文（仍转义）。
///
/// srvcert 的长度口径与 [`EMPTY_CERT_LEN`] 对齐必须经过它； certificate/key
/// 走的 [`normalize_pem`] 自己处理包装，不走这里。
fn strip_byte_array(raw: &str) -> &str {
    raw.strip_prefix("@ByteArray(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(raw)
}

/// 本机客户端身份，来自 ini 的 `[General]` 段。
#[derive(Debug, Clone)]
pub struct ClientIdentity {
    /// 客户端证书 PEM。
    pub cert_pem: String,
    /// 客户端私钥 PEM（PKCS#8 `BEGIN PRIVATE KEY`，Moonlight 用的就是这种）。
    pub key_pem: String,
    /// 客户端自己的 uniqueid，配对时作为 `uniqueid` 参数上报。
    pub uniqueid: String,
}

/// ini 里一条主机记录，只取与配对相关的字段。
#[derive(Debug, Clone, Default)]
pub struct Host {
    /// QSettings 数组下标（`2\uuid=...` 里的 2）。
    pub index: usize,
    pub hostname: String,
    /// 服务端 uniqueid（来自 `serverinfo` 的 `root.uniqueid`）。
    pub uuid: String,
    /// `localaddress` / `manualaddress` / `remoteaddress` / `ipv6address`，同一台主机可能有多个。
    pub addrs: Vec<String>,
    /// `srvcert` 内文长度，0 表示没有该键。
    pub cert_len: usize,
    /// 规整后的服务端证书 PEM。空壳证书（只有 BEGIN/END 两行）也会有值，
    /// 要判断「真的存了证书」请用 [`Host::has_cert`]。
    pub cert_pem: Option<String>,
}

impl Host {
    /// 是否真的存着一张服务端证书。
    pub fn has_cert(&self) -> bool {
        self.cert_len > EMPTY_CERT_LEN
    }

    /// 地址是否匹配（`ip` 只比 IP 部分，端口单独存）。
    pub fn matches_addr(&self, ip: &str) -> bool {
        // `manualaddress` 可能带端口（`ip:port`），比 IP 时也要能命中。
        self.addrs.iter().any(|a| {
            a.eq_ignore_ascii_case(ip)
                || a.rsplit_once(':')
                    .is_some_and(|(host, _port)| host.eq_ignore_ascii_case(ip))
        })
    }
}

/// ini 的完整快照。
#[derive(Debug, Clone, Default)]
pub struct State {
    /// 文件路径；`None` 表示这台机器上还没运行过 Moonlight，ini 不存在。
    pub path: Option<PathBuf>,
    pub identity: Option<ClientIdentity>,
    pub hosts: Vec<Host>,
}

impl State {
    /// 读 ini。文件不存在或解析失败都返回空快照，不报错 ——
    /// 判定逻辑对「读不到」的解释就是「当作没配对」，然后走配对流程。
    pub fn load(exe: &Path) -> Self {
        match locate(exe) {
            Some(path) => Self::load_at(&path),
            None => Self::default(),
        }
    }

    /// 按已知路径读。
    pub fn load_at(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self {
                path: Some(path.to_path_buf()),
                ..Self::default()
            };
        };
        let (identity, hosts) = parse(&text);
        Self {
            path: Some(path.to_path_buf()),
            identity,
            hosts,
        }
    }

    /// 地址匹配且证书非空的那条记录。
    pub fn certified_at(&self, ip: &str) -> Option<&Host> {
        self.hosts.iter().find(|h| h.has_cert() && h.matches_addr(ip))
    }

    /// 服务端 uniqueid 匹配的那条记录。
    pub fn with_uuid(&self, uuid: &str) -> Option<&Host> {
        let uuid = uuid.trim();
        if uuid.is_empty() {
            return None;
        }
        self.hosts
            .iter()
            .find(|h| h.uuid.eq_ignore_ascii_case(uuid))
    }
}

/// `Moonlight.ini` 的位置。
///
/// 便携版把 QSettings 落在 exe 同级的 `Moonlight Game Streaming Project\Moonlight.ini`；
/// 少数情况下会直接用 exe 同级的 `Moonlight.ini`，两个都试。
pub fn locate(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    for candidate in [
        dir.join("Moonlight Game Streaming Project").join("Moonlight.ini"),
        dir.join("Moonlight.ini"),
    ] {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// 写入时用的目标路径：已存在的优先，否则用便携版的标准位置（父目录不存在就退回 exe 同级）。
pub fn write_target(exe: &Path) -> PathBuf {
    if let Some(existing) = locate(exe) {
        return existing;
    }
    let dir = exe.parent().unwrap_or(Path::new("."));
    let nested = dir.join("Moonlight Game Streaming Project");
    if nested.is_dir() {
        nested.join("Moonlight.ini")
    } else {
        dir.join("Moonlight.ini")
    }
}

// ---------------------------------------------------------------------------
// 客户端身份写入（给 pairing/identity.rs 用）
// ---------------------------------------------------------------------------

/// QSettings 的值转义：`\` → `\\`，换行/回车/制表符转成字面转义序列。
///
/// 与 [`unescape_value`] 互为逆运算。单遍逐字符处理，天然保证「先转反斜杠
/// 再转换行」的顺序语义（不会把刚生成的 `\n` 再转一遍）。
fn escape_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 16);
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

/// QSettings 对 QByteArray 值的存储形式：`@ByteArray(转义内容)`。
/// PEM 是多行文本，Moonlight 读 ini 时要求这个包装。
fn byte_array_value(raw: &str) -> String {
    format!("@ByteArray({})", escape_value(raw))
}

/// 在 ini 文本里更新/插入 `[General]` 段的键值。
///
/// 已存在的键（段内首个精确匹配的 `key=` 行）原位替换；缺失的键按传入顺序
/// 紧跟在 `[General]` 头之后插入；整个文件没有 `[General]` 段时在文件头新建。
/// 行尾统一 CRLF —— QSettings 在 Windows 上写出的就是这个。
fn upsert_general(text: &str, fields: &[(&str, String)]) -> String {
    let mut lines: Vec<String> = text.lines().map(|l| l.trim_end().to_string()).collect();

    match lines.iter().position(|l| l.trim() == "[General]") {
        Some(header) => {
            // 段边界：header 之后到下一个 `[section]` 行之前。
            let end = lines[header + 1..]
                .iter()
                .position(|l| l.starts_with('[') && l.trim().ends_with(']'))
                .map(|off| header + 1 + off)
                .unwrap_or(lines.len());

            let mut missing: Vec<&(&str, String)> = fields.iter().collect();
            for line in lines[header + 1..end].iter_mut() {
                let Some((key, _)) = line.split_once('=') else {
                    continue;
                };
                let key = key.trim();
                if let Some(pos) = missing.iter().position(|(k, _)| *k == key) {
                    let (k, v) = missing.remove(pos);
                    *line = format!("{k}={v}");
                }
            }
            let mut insert_at = header + 1;
            for (k, v) in missing {
                lines.insert(insert_at, format!("{k}={v}"));
                insert_at += 1;
            }
        }
        None => {
            let mut out = vec!["[General]".to_string()];
            for (k, v) in fields {
                out.push(format!("{k}={v}"));
            }
            out.push(String::new());
            out.extend(lines);
            lines = out;
        }
    }

    let mut result = lines.join("\r\n");
    if !result.ends_with("\r\n") {
        result.push_str("\r\n");
    }
    result
}

/// 把客户端身份写进 ini 的 `[General]` 段（uniqueid / certificate / key）。
///
/// 全新设备 ini 还不存在：直接按 Moonlight 便携模式的标准位置**现场创建嵌套
/// 目录**再写入 —— 与 Moonlight 的读路径一致。不能走 [`write_target`] 的扁平
/// 回退（子目录不存在时它会给 `Moonlight.ini`，Moonlight 根本不读那里）。
pub fn write_identity(exe: &Path, identity: &ClientIdentity) -> Result<()> {
    let path = match locate(exe) {
        Some(p) => p,
        None => {
            let dir = exe.parent().unwrap_or(Path::new("."));
            let nested = dir.join("Moonlight Game Streaming Project");
            std::fs::create_dir_all(&nested)
                .with_context(|| format!("创建 Moonlight 配置目录失败：{}", nested.display()))?;
            nested.join("Moonlight.ini")
        }
    };

    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let fields = [
        ("uniqueid", identity.uniqueid.clone()),
        ("certificate", byte_array_value(&identity.cert_pem)),
        ("key", byte_array_value(&identity.key_pem)),
    ];
    let updated = upsert_general(&text, &fields);

    std::fs::write(&path, updated)
        .with_context(|| format!("写客户端身份失败：{}", path.display()))
}

// ---------------------------------------------------------------------------
// 解析
// ---------------------------------------------------------------------------

/// 解析整份 ini，返回（客户端身份, 主机列表）。
fn parse(text: &str) -> (Option<ClientIdentity>, Vec<Host>) {
    let mut section = String::new();
    let mut cert_pem = String::new();
    let mut key_pem = String::new();
    let mut uniqueid = String::new();
    let mut hosts: Vec<Host> = Vec::new();

    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
            continue;
        }
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        // 值可能是 `@ByteArray(...)`，也可能被 QSettings 加了双引号。
        let raw_value = raw.trim().trim_matches('"');
        let value = unescape_value(raw_value);

        match section.as_str() {
            "General" => match key {
                "certificate" => cert_pem = normalize_pem(&value),
                "key" => key_pem = normalize_pem(&value),
                "uniqueid" => uniqueid = value,
                _ => {}
            },
            "hosts" => {
                // 形如 `2\localaddress=...`；嵌套数组（`2\apps\1\name`）里 field 带反斜杠，
                // 下面匹配不到，自然忽略。
                let Some((idx, field)) = key.split_once('\\') else {
                    continue;
                };
                let Ok(idx) = idx.trim().parse::<usize>() else {
                    // `size=2` 这类段级键，跳过。
                    continue;
                };
                if hosts.len() <= idx {
                    hosts.resize_with(idx + 1, Host::default);
                }
                let host = &mut hosts[idx];
                host.index = idx;
                match field {
                    "hostname" => host.hostname = value.clone(),
                    "uuid" => host.uuid = value.clone(),
                    "localaddress" | "manualaddress" | "remoteaddress" | "ipv6address"
                        if !value.is_empty() =>
                    {
                        if !host.addrs.iter().any(|a| a == &value) {
                            host.addrs.push(value.clone());
                        }
                    }
                    "srvcert" => {
                        // 口径与 EMPTY_CERT_LEN 一致：剥掉 `@ByteArray(...)` 包装后的
                        // 转义长度。真实文件里 srvcert 一律带包装（空壳 = 56 内文 +
                        // 12 包装 = 68），不剥的话空壳会被误判成「有证书」。
                        host.cert_len = strip_byte_array(raw_value).len();
                        let pem = normalize_pem(&value);
                        host.cert_pem = if pem.is_empty() { None } else { Some(pem) };
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    let identity = if cert_pem.is_empty() || key_pem.is_empty() {
        None
    } else {
        Some(ClientIdentity {
            cert_pem,
            key_pem,
            uniqueid,
        })
    };

    (identity, hosts)
}

/// QSettings 的值反转义：`\\` → `\`，`\n` → 换行。
fn unescape_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some('\'') => out.push('\''),
            Some('"') => out.push('"'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// 把 `@ByteArray(...)` 里的 PEM 规整成「行尾都是 `\n`、末尾保留一个换行」。
fn normalize_pem(value: &str) -> String {
    let mut inner = value.trim().trim_matches('"');

    // QByteArray 在 ini 里写成 `@ByteArray(<转义后的内容>)`，这层包装要去掉，
    // 否则下游拿它当 PEM 解析会直接失败（`-----BEGIN` 前面多了 `@ByteArray(`）。
    if let Some(rest) = inner.strip_prefix("@ByteArray(") {
        inner = rest.strip_suffix(')').unwrap_or(rest);
    }

    if inner.trim().is_empty() {
        return String::new();
    }

    // 空壳（BEGIN/END 之间什么都没有）也走这条路径，会得到两行标记 + 两个换行。
    let mut out = String::with_capacity(inner.len() + 1);
    for line in inner.lines() {
        let line = line.trim_end();
        out.push_str(line);
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------------------
// 写入
// ---------------------------------------------------------------------------

/// 把服务端证书写进 ini，供 Moonlight 认为这台主机「已配对」。
///
/// `srvcert` 是唯一决定 Moonlight 能否用这条主机记录的字段：它非空时
/// Moonlight 才会走 HTTPS 并带 `uniqueid`（`nvhttp.cpp:1256`）。自研握手
/// 不启动 Moonlight，所以这张证书得我们自己落盘。
///
/// 已经有该主机的条目就只补字段，没有就新建一条最小条目（Moonlight 下次
/// 连上时会用 `serverinfo` 自己补全 `apps` / `remoteaddress` 等）。
pub fn upsert_host_cert(
    path: &Path,
    ip: &str,
    port: u16,
    hostname: &str,
    server_uuid: &str,
    server_cert_pem: &str,
) -> Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let crlf = text.contains("\r\n");
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    // split 在结尾会多出一个空串，先去掉，最后统一补行尾。
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    // --- 定位 [hosts] 段 ---
    let header = lines
        .iter()
        .position(|l| l.trim() == "[hosts]");
    let header = match header {
        Some(i) => i,
        None => {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push("[hosts]".to_string());
            lines.push("size=0".to_string());
            lines.len() - 2
        }
    };
    let section_end = lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());

    // --- 收集现有条目 ---
    let mut indices: Vec<usize> = Vec::new();
    for line in &lines[header + 1..section_end] {
        if let Some((idx, _)) = line.split_once('\\') {
            if let Ok(idx) = idx.trim().parse::<usize>() {
                if !indices.contains(&idx) {
                    indices.push(idx);
                }
            }
        }
    }

    // --- 选中要写的下标：先按地址找（优先已带证书的），再按 uuid 找，都没有就新建 ---
    let mut target: Option<usize> = None;
    let mut best_has_cert = false;
    for &idx in &indices {
        let addrs = field_values(&lines[header + 1..section_end], idx, &["localaddress", "manualaddress", "remoteaddress", "ipv6address"]);
        if !addrs.iter().any(|a| a.eq_ignore_ascii_case(ip)) {
            continue;
        }
        let has_cert = raw_field_len(&lines[header + 1..section_end], idx, "srvcert")
            .is_some_and(|n| n > EMPTY_CERT_LEN);
        if target.is_none() || (has_cert && !best_has_cert) {
            target = Some(idx);
            best_has_cert = has_cert;
        }
    }
    if target.is_none() && !server_uuid.trim().is_empty() {
        for &idx in &indices {
            let uuids = field_values(&lines[header + 1..section_end], idx, &["uuid"]);
            if uuids.iter().any(|u| u.eq_ignore_ascii_case(server_uuid.trim())) {
                target = Some(idx);
                break;
            }
        }
    }
    let idx = target.unwrap_or_else(|| indices.iter().copied().max().unwrap_or(0) + 1);

    // --- 写字段 ---
    let cert_value = format!("@ByteArray({})", escape_value(&normalize_pem(server_cert_pem)));
    let fields: [(&str, String); 5] = [
        ("hostname", hostname.to_string()),
        ("uuid", server_uuid.trim().to_string()),
        ("localaddress", ip.to_string()),
        ("localport", port.to_string()),
        ("srvcert", cert_value),
    ];

    for (field, value) in fields {
        set_field(&mut lines, header, idx, field, &value);
    }

    // --- 维护数组长度 ---
    //
    // 插入过字段后段尾会移动，所以这里重新定位，不能复用上面的 `section_end`。
    let section_end = lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());

    let mut max_idx = 0usize;
    for line in &lines[header + 1..section_end] {
        if let Some((head, _)) = line.split_once('\\') {
            if let Ok(i) = head.trim().parse::<usize>() {
                max_idx = max_idx.max(i);
            }
        }
    }
    let size_line = lines[header + 1..section_end]
        .iter()
        .position(|l| l.trim_start().starts_with("size="))
        .map(|i| header + 1 + i);
    match size_line {
        Some(i) => lines[i] = format!("size={max_idx}"),
        None => lines.insert(header + 1, format!("size={max_idx}")),
    }

    let mut out = lines.join("\n");
    if crlf {
        out = out.replace('\n', "\r\n");
    }
    out.push_str(if crlf { "\r\n" } else { "\n" });

    std::fs::write(path, out).with_context(|| format!("写入 {} 失败", path.display()))?;
    Ok(())
}

/// 某字段原始值（**未反转义**）的长度，值带 `@ByteArray(...)` 包装时剥掉再量。
///
/// `srvcert` 是否为空壳要按「内文转义长度」判断：空壳内文正好 `EMPTY_CERT_LEN`
/// 长；反转义后换行会从两字符变一字符，口径就不对了。
fn raw_field_len(lines: &[String], idx: usize, field: &str) -> Option<usize> {
    let prefix = format!("{idx}\\{field}=");
    lines.iter().find_map(|l| {
        l.strip_prefix(&prefix)
            .map(|v| strip_byte_array(v.trim().trim_matches('"')).len())
    })
}

/// 删除 `[hosts]` 里与指定地址匹配的条目（「删除设备」时清配对记录）。
///
/// `ip` 只比地址部分（端口单独存在 `localport` 等字段里，不影响匹配），
/// 条目的 `localaddress` / `manualaddress` / `remoteaddress` / `ipv6address`
/// 任一命中即整条删除。QSettings 数组不允许空洞，删完把剩余条目按下标
/// 收紧重排，并把段尾 `size=` 改成剩余条目数（没有剩余时为 0）。
///
/// 返回删除的条目数（0 表示本来就没有匹配的记录）。
/// ini 不存在、没有 `[hosts]` 段都按「无记录」处理，不报错。
pub fn remove_host_by_addr(path: &Path, ip: &str) -> Result<usize> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    if !text.contains("[hosts]") {
        return Ok(0);
    }
    let crlf = text.contains("\r\n");
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    let Some(header) = lines
        .iter()
        .position(|l| l.trim() == "[hosts]")
    else {
        return Ok(0);
    };
    let section_end = lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());

    // 找出要删的条目下标：任一地址字段命中即删。
    let mut remove_idx: Vec<usize> = Vec::new();
    let mut indices: Vec<usize> = Vec::new();
    for line in &lines[header + 1..section_end] {
        if let Some((idx, _)) = line.split_once('\\') {
            if let Ok(idx) = idx.trim().parse::<usize>() {
                if !indices.contains(&idx) {
                    indices.push(idx);
                }
            }
        }
    }
    for &idx in &indices {
        let addrs = field_values(
            &lines[header + 1..section_end],
            idx,
            &["localaddress", "manualaddress", "remoteaddress", "ipv6address"],
        );
        if addrs.iter().any(|a| a.eq_ignore_ascii_case(ip)) {
            remove_idx.push(idx);
        }
    }
    if remove_idx.is_empty() {
        return Ok(0);
    }

    // 重建段内容：跳过被删条目的行，剩余条目按下标收紧重排（保持原顺序）。
    let mut renumber: Vec<(usize, usize)> = Vec::new(); // 旧下标 -> 新下标
    for (new_idx, old_idx) in indices
        .iter()
        .filter(|i| !remove_idx.contains(i))
        .enumerate()
    {
        renumber.push((*old_idx, new_idx));
    }

    let mut kept: Vec<String> = Vec::new();
    for line in &lines[header + 1..section_end] {
        let matches_removed = remove_idx.iter().any(|&idx| {
            line.strip_prefix(&format!("{idx}\\"))
                .is_some_and(|rest| rest.contains('='))
        });
        if matches_removed {
            continue;
        }
        // 剩余条目行重排下标；size= 等无下标的键原样保留。
        let mut replaced = None;
        for &(old_idx, new_idx) in &renumber {
            if let Some(rest) = line.strip_prefix(&format!("{old_idx}\\")) {
                replaced = Some(format!("{new_idx}\\{rest}"));
                break;
            }
        }
        kept.push(replaced.unwrap_or_else(|| line.clone()));
    }

    let mut out_lines: Vec<String> = lines[..=header].to_vec();
    out_lines.extend(kept);
    out_lines.extend(lines[section_end..].to_vec());

    // 段尾移动过，重新定位再写 size=（最大新下标 + 1；没有条目时为 0）。
    let new_section_end = out_lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))
        .map(|(i, _)| i)
        .unwrap_or(out_lines.len());
    let max_idx = out_lines[header + 1..new_section_end]
        .iter()
        .filter_map(|l| {
            l.split_once('\\')
                .and_then(|(head, _)| head.trim().parse::<usize>().ok())
        })
        .max()
        .map_or(0, |m| m + 1);
    let size_line = out_lines[header + 1..new_section_end]
        .iter()
        .position(|l| l.trim_start().starts_with("size="))
        .map(|i| header + 1 + i);
    match size_line {
        Some(i) => out_lines[i] = format!("size={max_idx}"),
        None => out_lines.insert(header + 1, format!("size={max_idx}")),
    }

    let mut out = out_lines.join("\n");
    if crlf {
        out = out.replace('\n', "\r\n");
    }
    out.push_str(if crlf { "\r\n" } else { "\n" });
    std::fs::write(path, out).with_context(|| format!("写入 {} 失败", path.display()))?;
    Ok(remove_idx.len())
}

/// 取某条目下若干字段的原始值（未反转义）。
fn field_values(lines: &[String], idx: usize, fields: &[&str]) -> Vec<String> {
    let prefix = format!("{idx}\\");
    let mut out = Vec::new();
    for line in lines {
        let Some(rest) = line.strip_prefix(&prefix) else {
            continue;
        };
        let Some((key, raw)) = rest.split_once('=') else {
            continue;
        };
        if fields.contains(&key) {
            out.push(unescape_value(raw.trim().trim_matches('"')));
        }
    }
    out
}

/// 写入/覆盖某条目的一个字段。字段不存在时插在该条目最后一个字段之后。
fn set_field(lines: &mut Vec<String>, header: usize, idx: usize, field: &str, value: &str) {
    let key_prefix = format!("{idx}\\{field}=");
    let line = format!("{key_prefix}{value}");

    // 已存在就整行替换。
    if let Some(i) = lines.iter().position(|l| l.starts_with(&key_prefix)) {
        lines[i] = line;
        return;
    }

    // 不存在：插在该条目最后一行之后；条目还不存在就追加到段尾。
    let section_end = lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))
        .map(|(i, _)| i)
        .unwrap_or(lines.len());

    let mut last: Option<usize> = None;
    for i in header + 1..section_end {
        // 只认 `N\` 或 `N\xxx`，别把 `size=` 算进去。
        let is_entry = lines[i]
            .split_once('\\')
            .and_then(|(head, _)| head.trim().parse::<usize>().ok())
            == Some(idx);
        if is_entry {
            last = Some(i);
        }
    }

    let insert_at = match last {
        Some(i) => i + 1,
        // 段里只有 size= 时插在表头后面。
        None => header + 1,
    };
    lines.insert(insert_at, line);
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = concat!(
        "[General]\r\n",
        "certificate=\"@ByteArray(-----BEGIN CERTIFICATE-----\\nMIIB\\n-----END CERTIFICATE-----\\n)\"\r\n",
        "key=\"@ByteArray(-----BEGIN PRIVATE KEY-----\\nMIIE\\n-----END PRIVATE KEY-----\\n)\"\r\n",
        "uniqueid=f3a8a0904c23ead3\r\n",
        "\r\n",
        "[hosts]\r\n",
        "1\\hostname=DESKTOP-QIRC7MT\r\n",
        "1\\uuid=744600EA-0D22-DF03-068B-46092D777A20\r\n",
        "1\\localaddress=10.144.1.2\r\n",
        "1\\srvcert=@ByteArray(-----BEGIN CERTIFICATE-----\\n-----END CERTIFICATE-----\\n)\r\n",
        "1\\apps\\size=0\r\n",
        "size=2\r\n",
        "2\\hostname=belink-ser6\r\n",
        "2\\uuid=D580E8B6-6DC0-1C0B-B11F-797C94BEBC36\r\n",
        "2\\localaddress=10.144.1.3\r\n",
        "2\\srvcert=@ByteArray(-----BEGIN CERTIFICATE-----\\nMIIC0jCC\\n-----END CERTIFICATE-----\\n)\r\n",
        "\r\n",
        "[gcmapping]\r\n",
        "size=0\r\n",
    );

    #[test]
    fn parses_identity_and_hosts() {
        let (identity, hosts) = parse(SAMPLE);
        let identity = identity.expect("identity");
        assert_eq!(identity.uniqueid, "f3a8a0904c23ead3");
        assert!(
            identity.cert_pem.starts_with("-----BEGIN CERTIFICATE-----"),
            "必须剥掉 @ByteArray( 包装：{}",
            identity.cert_pem
        );
        assert!(
            identity.key_pem.starts_with("-----BEGIN PRIVATE KEY-----"),
            "{}",
            identity.key_pem
        );

        // 下标从 1 开始，0 号是空洞；这里按 QSettings 的写法保留。
        let empty = hosts.iter().find(|h| h.index == 1).expect("host 1");
        assert_eq!(empty.hostname, "DESKTOP-QIRC7MT");
        assert!(!empty.has_cert(), "空壳证书不算已配对");
        assert_eq!(empty.cert_len, EMPTY_CERT_LEN);

        let paired = hosts.iter().find(|h| h.index == 2).expect("host 2");
        assert!(paired.has_cert());
        assert!(paired.matches_addr("10.144.1.3"));
        assert_eq!(paired.uuid, "D580E8B6-6DC0-1C0B-B11F-797C94BEBC36");
    }

    #[test]
    fn state_lookup_by_addr_and_uuid() {
        let (identity, hosts) = parse(SAMPLE);
        let state = State {
            path: None,
            identity,
            hosts,
        };
        assert!(state.certified_at("10.144.1.3").is_some());
        assert!(state.certified_at("10.144.1.2").is_none());
        assert!(state
            .with_uuid("D580E8B6-6DC0-1C0B-B11F-797C94BEBC36")
            .is_some());
    }

    #[test]
    fn escape_roundtrip() {
        let pem = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
        let escaped = escape_value(pem);
        assert!(!escaped.contains('\n'));
        assert_eq!(unescape_value(&escaped), pem);
    }

    /// 假的多行 PEM，只用来验证转义与长度口径。
    const TEST_PEM: &str =
        "-----BEGIN CERTIFICATE-----\nMIIC0jCCAboCCQDL\n-----END CERTIFICATE-----\n";

    fn temp_ini(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("easy-remote-ini-{name}"));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("Moonlight.ini");
        std::fs::write(&path, SAMPLE).unwrap();
        path
    }

    #[test]
    fn upsert_adds_new_host_and_bumps_size() {
        let path = temp_ini("upsert-new");
        upsert_host_cert(&path, "10.144.9.9", 48989, "peer", "ABC-123", TEST_PEM).unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\r\n"), "应当保持 CRLF");
        assert!(text.contains("3\\localaddress=10.144.9.9"), "{text}");
        assert!(text.contains("3\\uuid=ABC-123"), "{text}");
        assert!(text.contains("size=3"), "{text}");

        let host = State::load_at(&path)
            .hosts
            .into_iter()
            .find(|h| h.index == 3)
            .expect("新条目");
        assert!(host.has_cert());
        assert!(host.matches_addr("10.144.9.9"));
        assert_eq!(host.uuid, "ABC-123");
    }

    #[test]
    fn upsert_fills_empty_cert_in_place() {
        let path = temp_ini("upsert-fill");
        // host 1 是空壳证书（10.144.1.2），应该原地补上而不是新增一条。
        upsert_host_cert(&path, "10.144.1.2", 48989, "DESKTOP-QIRC7MT", "744600EA", TEST_PEM).unwrap();

        let state = State::load_at(&path);
        assert_eq!(state.hosts.iter().filter(|h| h.has_cert()).count(), 2);
        let host = state.hosts.iter().find(|h| h.index == 1).expect("host 1");
        assert!(host.has_cert());

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("size=2"), "{text}");
        assert!(!text.contains("size=3"), "{text}");
    }

    #[test]
    fn upsert_matches_by_uuid_when_address_differs() {
        let path = temp_ini("upsert-uuid");
        // 地址对不上，但 uuid 是 host 2 的 —— 应当写回 host 2。
        upsert_host_cert(
            &path,
            "10.144.7.7",
            48989,
            "belink-ser6",
            "D580E8B6-6DC0-1C0B-B11F-797C94BEBC36",
            TEST_PEM,
        )
        .unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("2\\localaddress=10.144.7.7"), "{text}");
        assert!(!text.contains("3\\localaddress"), "{text}");
        assert!(text.contains("size=2"), "{text}");
    }
}
