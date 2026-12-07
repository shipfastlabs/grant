use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct GrantConfig {
    #[env("GRANT_SUPER_ADMIN")]
    pub super_admin: Option<String>,
}
