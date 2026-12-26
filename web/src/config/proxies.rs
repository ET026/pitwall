use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// The addresses or networks of the reverse proxies whose `X-Forwarded-*` headers we believe.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
