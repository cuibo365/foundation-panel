//! 极简 XML 取值工具。
//!
//! 只为读 Sunshine / GameStream 的那几种固定响应，不引入解析器：
//!
//! ```xml
//! <?xml version="1.0" encoding="utf-8"?>
//! <root status_code="200"><paired>1</paired><plaincert>4d4949...</plaincert></root>
//! ```
//!
//! 规则：**取第一个同名标签**。这些响应里同名标签不会重复出现；真出现重复时
//! 第一个就是 GameStream 客户端一直用的那个（Qt 侧也是 `getXmlString` 取首个）。

/// 取 `<name>值</name>` 里的值。
pub fn tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

/// 取同名标签是否等于某个值（`<paired>1</paired>` → true）。
///
/// 参数名不能叫 `tag` —— 会遮蔽上面同名的 `tag` 函数，调用点变成
/// 「expected function, found `&str`」。
pub fn tag_eq(xml: &str, name: &str, expect: &str) -> bool {
    tag(xml, name).is_some_and(|v| v == expect)
}

/// 取根节点属性，如 `status_code="200"`。
pub fn attr(xml: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<root status_code="200"><paired>1</paired><plaincert>4d4949</plaincert></root>"#;

    #[test]
    fn reads_tag_and_attr() {
        assert_eq!(tag(SAMPLE, "paired").as_deref(), Some("1"));
        assert_eq!(tag(SAMPLE, "plaincert").as_deref(), Some("4d4949"));
        assert!(tag_eq(SAMPLE, "paired", "1"));
        assert_eq!(attr(SAMPLE, "status_code").as_deref(), Some("200"));
        assert!(tag(SAMPLE, "missing").is_none());
        assert!(attr(SAMPLE, "missing").is_none());
    }
}
