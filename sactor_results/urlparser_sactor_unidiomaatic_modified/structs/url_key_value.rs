#[derive(Debug, Clone)]
pub struct UrlKeyValue<'a> {
    pub key: &'a str,
    pub value: &'a str,
}
