use laravel::console::{Console, command};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::queue::{Queueable, job};

pub mod contracts {
    pub fn module_name() -> &'static str { "probe" }
}

mod internal {
    #[allow(dead_code)]
    pub(crate) fn secret() -> u8 { 42 }
}

laravel::db::migrations!(pub fn tenant_migrations = "migrations");

/// The module's single entry point into the application (ADR-010 / REPOSITORY_STRUCTURE).
pub struct ProbeServiceProvider;

impl ServiceProvider for ProbeServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

/// Probe command defined inside a module crate.
#[command("probe:hello")]
async fn hello(console: &mut Console) {
    console.info("hello from the erp-probe module crate");
}

#[derive(Queueable)]
pub struct ModuleProbeJob {
    pub note: String,
}

#[job]
impl ModuleProbeJob {
    pub async fn handle(self) -> laravel::Result<()> {
        tracing::info!(note = %self.note, "module job ran");
        Ok(())
    }
}

#[command("probe:dispatch")]
async fn dispatch(console: &mut Console) -> laravel::Result<()> {
    ModuleProbeJob { note: "from module crate".into() }.dispatch().await?;
    console.info("dispatched ModuleProbeJob");
    Ok(())
}
