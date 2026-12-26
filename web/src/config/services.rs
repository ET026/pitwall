use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct OpenF1 {
    /// Where race data comes from. Point it at a mirror or a local stand-in to not use the real API.
    #[env("OPENF1_BASE_URL", default = "https://api.openf1.org/v1")]
    pub base_url: String,
}
