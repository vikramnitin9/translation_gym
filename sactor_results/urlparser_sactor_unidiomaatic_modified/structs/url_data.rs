#[derive(Debug, Clone)]
pub struct UrlData<'a> {
    pub whole_url: Option<String>,
    pub protocol: Option<&'a str>,
    pub userinfo: Option<&'a str>,
    pub host: Option<&'a str>,
    pub port: Option<&'a str>,
    pub path: Option<&'a str>,
    pub query: Option<&'a [UrlKeyValue<'a>]>,
    pub fragment: Option<&'a str>,
}
