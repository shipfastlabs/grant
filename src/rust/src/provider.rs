use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

laravel::db::migrations!(fn migrations = "database/migrations");

pub struct GrantServiceProvider;

impl ServiceProvider for GrantServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}
