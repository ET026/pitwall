use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Registration {
    /// Whether anyone who can reach this instance may create an account.
    #[env("REGISTRATION_OPEN", default = true)]
    pub open: bool,
}
