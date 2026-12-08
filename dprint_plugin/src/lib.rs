use crate::config::resolve_config;
use dprint_core::{
    configuration::{ConfigKeyMap, GlobalConfiguration},
    plugins::{
        CheckConfigUpdatesMessage, ConfigChange, FormatError, FormatResult, PluginInfo,
        PluginResolveConfigurationResult, SyncFormatRequest, SyncHostFormatRequest,
        SyncPluginHandler, format_file_bytes_as_text, is_same_text,
    },
};
use malva::{config::FormatOptions, detect_syntax, format_text};

mod config;

pub struct MalvaPluginHandler;

impl SyncPluginHandler<FormatOptions> for MalvaPluginHandler {
    fn plugin_info(&mut self) -> PluginInfo {
        let version = env!("CARGO_PKG_VERSION").to_string();
        PluginInfo {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: version.clone(),
            config_key: "malva".to_string(),
            help_url: "https://github.com/g-plane/malva".to_string(),
            config_schema_url: format!(
                "https://plugins.dprint.dev/g-plane/malva/v{version}/schema.json",
            ),
            update_url: Some("https://plugins.dprint.dev/g-plane/malva/latest.json".into()),
            supports_range_formatting: false,
            skip_stable_format: false,
        }
    }

    fn license_text(&mut self) -> String {
        include_str!("../../LICENSE").into()
    }

    fn resolve_config(
        &mut self,
        config: ConfigKeyMap,
        global_config: &GlobalConfiguration,
    ) -> PluginResolveConfigurationResult<FormatOptions> {
        resolve_config(config, global_config)
    }

    fn check_config_updates(
        &self,
        _: CheckConfigUpdatesMessage,
    ) -> Result<Vec<ConfigChange>, FormatError> {
        Ok(Vec::new())
    }

    fn format(
        &mut self,
        request: SyncFormatRequest<FormatOptions>,
        _: impl FnMut(SyncHostFormatRequest) -> FormatResult,
    ) -> FormatResult {
        let Some(syntax) = detect_syntax(request.file_path) else {
            return Err(format!(
                "unknown file extension of file: {}",
                request.file_path.display()
            )
            .into());
        };
        format_file_bytes_as_text(request.file_bytes, request.range, |source, _| {
            format_text(&source, syntax, request.config)
                .map(|formatted| (!is_same_text(&formatted, &*source)).then_some(formatted))
                .map_err(FormatError::new)
        })
    }
}

#[cfg(target_arch = "wasm32")]
dprint_core::generate_plugin_code!(MalvaPluginHandler, MalvaPluginHandler, FormatOptions);
