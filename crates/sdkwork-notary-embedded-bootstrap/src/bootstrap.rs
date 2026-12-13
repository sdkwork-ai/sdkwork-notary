use std::sync::Arc;

use axum::Router;
use sdkwork_database_config::DatabaseConfig;
use sdkwork_database_id::{IdGenerator, NodeAllocatorConfig, NodeLease, SnowflakeNodeAllocator};
use sdkwork_database_sqlx::{create_pool_from_config, DatabasePool};
use sdkwork_notary_case_repository_sqlx::{
    bootstrap_notary_database, connect_notary_database_pool_from_env, PostgresNotaryCaseRepository,
};
use sdkwork_routes_notary_app_api::{NotaryAppApiServicePort, NotaryAppRuntimeService};
use sdkwork_routes_notary_backend_api::{NotaryBackendApiServicePort, NotaryBackendRuntimeService};

use crate::adapters::{CommerceOrderPort, DriveWorkspacePort, IamSqlxAppbasePort};

pub struct EmbeddedNotaryAssembly {
    pub router: Router,
    pub app_router: Router,
    pub backend_router: Router,
    database_pools: Vec<DatabasePool>,
    _merchandise_id_node_lease: NodeLease,
}

impl EmbeddedNotaryAssembly {
    pub fn database_pools(&self) -> &[DatabasePool] {
        &self.database_pools
    }
}

pub async fn assemble_embedded_notary_application_router_from_env(
) -> Result<EmbeddedNotaryAssembly, String> {
    let _ = dotenvy::dotenv();
    let notary_pool = connect_notary_database_pool_from_env()
        .await
        .map_err(|error| error.to_string())?;
    let _notary_host = bootstrap_notary_database(notary_pool.clone()).await?;
    let iam_pool = connect_service_database_pool_from_env("IAM").await?;
    let commerce_pool = connect_service_database_pool_from_env("COMMERCE").await?;
    let drive_pool = connect_service_database_pool_from_env("DRIVE").await?;
    let runtime = resolve_embedded_notary_runtime_config();

    assemble_embedded_notary_application_router(
        notary_pool,
        iam_pool,
        commerce_pool,
        drive_pool,
        runtime,
    )
    .await
}

/// Assemble the embedded Notary router against a caller-provided process-wide
/// database pool so the platform cloud gateway can share its PostgreSQL pool
/// across all embedded dependency workspaces.
pub async fn assemble_embedded_notary_application_router_with_pool(
    pool: DatabasePool,
) -> Result<EmbeddedNotaryAssembly, String> {
    assemble_embedded_notary_application_router(
        pool.clone(),
        pool.clone(),
        pool.clone(),
        pool,
        resolve_embedded_notary_runtime_config(),
    )
    .await
}

pub async fn assemble_embedded_notary_application_router(
    notary_pool: DatabasePool,
    iam_pool: DatabasePool,
    commerce_pool: DatabasePool,
    drive_pool: DatabasePool,
    runtime: EmbeddedNotaryRuntimeConfig,
) -> Result<EmbeddedNotaryAssembly, String> {
    let (merchandise_id_generator, merchandise_id_node_lease) =
        SnowflakeNodeAllocator::allocate_process_generator(
            &commerce_pool,
            &NodeAllocatorConfig::from_service_name("sdkwork-notary-merchandise"),
        )
        .await
        .map_err(|error| format!("allocate Merchandise Snowflake node failed: {error}"))?;
    let merchandise_id_generator: Arc<dyn IdGenerator> = Arc::new(merchandise_id_generator);
    let (app_router, backend_router) = match notary_pool.clone() {
        DatabasePool::Sqlite(_, _) => {
            return Err(
                "notary embedded runtime requires a PostgreSQL pool (DATABASE_SPEC: authoritative-server persistence is PostgreSQL only)"
                    .to_string(),
            );
        }
        DatabasePool::Postgres(pool, _) => {
            let repository =
                PostgresNotaryCaseRepository::new(pool, runtime.operator_user_id.clone());
            build_notary_router(
                iam_pool.clone(),
                commerce_pool.clone(),
                drive_pool.clone(),
                runtime,
                merchandise_id_generator,
                repository.clone(),
                repository,
            )
            .await?
        }
    };

    let router = app_router.clone().merge(backend_router.clone());
    Ok(EmbeddedNotaryAssembly {
        router,
        app_router,
        backend_router,
        database_pools: vec![notary_pool, iam_pool, commerce_pool, drive_pool],
        _merchandise_id_node_lease: merchandise_id_node_lease,
    })
}

async fn build_notary_router<Repository>(
    iam_pool: DatabasePool,
    commerce_pool: DatabasePool,
    drive_pool: DatabasePool,
    runtime: EmbeddedNotaryRuntimeConfig,
    merchandise_id_generator: Arc<dyn IdGenerator>,
    app_repository: Repository,
    backend_repository: Repository,
) -> Result<(Router, Router), String>
where
    Repository:
        sdkwork_notary_case_service::NotaryCaseRepositoryPort + Clone + Send + Sync + 'static,
{
    let app_drive = DriveWorkspacePort::new(
        drive_pool.clone(),
        runtime.tenant_id.as_str(),
        runtime.operator_user_id.as_str(),
    )
    .await
    .map_err(|error| error.message().to_string())?;
    let backend_drive = DriveWorkspacePort::new(
        drive_pool,
        runtime.tenant_id.as_str(),
        runtime.operator_user_id.as_str(),
    )
    .await
    .map_err(|error| error.message().to_string())?;

    let app_service: Arc<dyn NotaryAppApiServicePort> = Arc::new(NotaryAppRuntimeService::new(
        IamSqlxAppbasePort::new(iam_pool.clone(), runtime.development_mode),
        CommerceOrderPort::new(
            commerce_pool.clone(),
            merchandise_id_generator.clone(),
            runtime.tenant_id.as_str(),
            runtime.operator_user_id.as_str(),
        )
        .map_err(|error| error.message().to_string())?,
        app_drive,
        app_repository,
    ));
    let backend_service: Arc<dyn NotaryBackendApiServicePort> =
        Arc::new(NotaryBackendRuntimeService::new(
            IamSqlxAppbasePort::new(iam_pool, runtime.development_mode),
            CommerceOrderPort::new(
                commerce_pool,
                merchandise_id_generator,
                runtime.tenant_id.as_str(),
                runtime.operator_user_id.as_str(),
            )
            .map_err(|error| error.message().to_string())?,
            backend_drive,
            backend_repository,
        ));

    Ok((
        sdkwork_routes_notary_app_api::gateway_mount(app_service),
        sdkwork_routes_notary_backend_api::gateway_mount(backend_service),
    ))
}

#[derive(Clone, Debug)]
pub struct EmbeddedNotaryRuntimeConfig {
    pub tenant_id: String,
    pub operator_user_id: String,
    pub development_mode: bool,
}

fn resolve_embedded_notary_runtime_config() -> EmbeddedNotaryRuntimeConfig {
    let environment = std::env::var("SDKWORK_NOTARY_ENVIRONMENT")
        .or_else(|_| std::env::var("SDKWORK_IM_ENVIRONMENT"))
        .unwrap_or_else(|_| "development".to_owned());
    let development_mode = !environment.eq_ignore_ascii_case("production");
    let tenant_id = std::env::var("SDKWORK_NOTARY_TENANT_ID")
        .or_else(|_| std::env::var("SDKWORK_KNOWLEDGEBASE_TENANT_ID"))
        .unwrap_or_else(|_| "100001".to_owned());
    let operator_user_id = std::env::var("SDKWORK_NOTARY_OPERATOR_ID")
        .or_else(|_| std::env::var("SDKWORK_KNOWLEDGEBASE_OPERATOR_ID"))
        .unwrap_or_else(|_| "system".to_owned());

    EmbeddedNotaryRuntimeConfig {
        tenant_id,
        operator_user_id,
        development_mode,
    }
}

async fn connect_service_database_pool_from_env(service: &str) -> Result<DatabasePool, String> {
    let config = DatabaseConfig::from_env(service)
        .map_err(|error| format!("read {service} database config failed: {error}"))?;
    create_pool_from_config(config)
        .await
        .map_err(|error| format!("create {service} database pool failed: {error}"))
}
