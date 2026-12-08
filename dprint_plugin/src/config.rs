use dprint_core::{
    configuration::{
        ConfigKeyMap, ConfigurationDiagnostic, GlobalConfiguration, NewLineKind,
        get_nullable_value, get_unknown_property_diagnostics, get_value,
    },
    plugins::{FileMatchingInfo, PluginResolveConfigurationResult},
};
use malva::config::*;

pub(crate) fn resolve_config(
    mut config: ConfigKeyMap,
    global_config: &GlobalConfiguration,
) -> PluginResolveConfigurationResult<FormatOptions> {
    let mut diagnostics = Vec::new();
    let malva_config = FormatOptions {
        layout: LayoutOptions {
            print_width: get_value(
                &mut config,
                "printWidth",
                global_config.line_width.unwrap_or(80),
                &mut diagnostics,
            ) as usize,
            use_tabs: get_value(
                &mut config,
                "useTabs",
                global_config.use_tabs.unwrap_or_default(),
                &mut diagnostics,
            ),
            indent_width: get_value(
                &mut config,
                "indentWidth",
                global_config.indent_width.unwrap_or(2),
                &mut diagnostics,
            ) as usize,
            line_break: match &*get_value(
                &mut config,
                "lineBreak",
                match global_config.new_line_kind {
                    Some(NewLineKind::LineFeed) => "lf",
                    Some(NewLineKind::CarriageReturnLineFeed) => "crlf",
                    _ => "lf",
                }
                .to_string(),
                &mut diagnostics,
            ) {
                "lf" => LineBreak::Lf,
                "crlf" => LineBreak::Crlf,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "lineBreak".into(),
                        message: "invalid value for config `lineBreak`".into(),
                    });
                    LineBreak::Lf
                }
            },
        },
        language: LanguageOptions {
            hex_case: match &*get_value(
                &mut config,
                "hexCase",
                "lower".to_string(),
                &mut diagnostics,
            ) {
                "ignore" => HexCase::Ignore,
                "lower" => HexCase::Lower,
                "upper" => HexCase::Upper,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "hexCase".into(),
                        message: "invalid value for config `hexCase`".into(),
                    });
                    Default::default()
                }
            },
            hex_color_length: get_nullable_value::<String>(
                &mut config,
                "hexColorLength",
                &mut diagnostics,
            )
            .as_deref()
            .and_then(|value| match value {
                "short" => Some(HexColorLength::Short),
                "long" => Some(HexColorLength::Long),
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "hexColorLength".into(),
                        message: "invalid value for config `hexColorLength`".into(),
                    });
                    None
                }
            }),
            quotes: match &*get_value(
                &mut config,
                "quotes",
                "alwaysDouble".to_string(),
                &mut diagnostics,
            ) {
                "alwaysDouble" => Quotes::AlwaysDouble,
                "alwaysSingle" => Quotes::AlwaysSingle,
                "preferDouble" => Quotes::PreferDouble,
                "preferSingle" => Quotes::PreferSingle,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "quotes".into(),
                        message: "invalid value for config `quotes`".into(),
                    });
                    Default::default()
                }
            },
            attr_selector_quotes: get_nullable_value::<String>(
                &mut config,
                "attrSelector.quotes",
                &mut diagnostics,
            )
            .as_deref()
            .and_then(|value| match value {
                "alwaysDouble" => Some(Quotes::AlwaysDouble),
                "alwaysSingle" => Some(Quotes::AlwaysSingle),
                "preferDouble" => Some(Quotes::PreferDouble),
                "preferSingle" => Some(Quotes::PreferSingle),
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "attrSelector.quotes".into(),
                        message: "invalid value for config `attrSelector.quotes`".into(),
                    });
                    None
                }
            }),
            operator_linebreak: match &*get_value(
                &mut config,
                "operatorLinebreak",
                "after".to_string(),
                &mut diagnostics,
            ) {
                "before" => OperatorLineBreak::Before,
                "after" => OperatorLineBreak::After,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "operatorLinebreak".into(),
                        message: "invalid value for config `operatorLinebreak`".into(),
                    });
                    Default::default()
                }
            },
            block_selector_linebreak: match &*get_value(
                &mut config,
                "blockSelectorLinebreak",
                "consistent".to_string(),
                &mut diagnostics,
            ) {
                "always" => BlockSelectorLineBreak::Always,
                "consistent" => BlockSelectorLineBreak::Consistent,
                "wrap" => BlockSelectorLineBreak::Wrap,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "blockSelectorLinebreak".into(),
                        message: "invalid value for config `blockSelectorLinebreak`".into(),
                    });
                    Default::default()
                }
            },
            omit_number_leading_zero: get_value(
                &mut config,
                "omitNumberLeadingZero",
                false,
                &mut diagnostics,
            ),
            trailing_comma: get_value(&mut config, "trailingComma", false, &mut diagnostics),
            format_comments: get_value(&mut config, "formatComments", false, &mut diagnostics),
            align_comments: get_value(&mut config, "alignComments", true, &mut diagnostics),
            linebreak_in_pseudo_parens: get_value(
                &mut config,
                "linebreakInPseudoParens",
                false,
                &mut diagnostics,
            ),
            declaration_order: get_nullable_value::<String>(
                &mut config,
                "declarationOrder",
                &mut diagnostics,
            )
            .as_deref()
            .and_then(|value| match value {
                "alphabetical" => Some(DeclarationOrder::Alphabetical),
                "smacss" => Some(DeclarationOrder::Smacss),
                "concentric" => Some(DeclarationOrder::Concentric),
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "declarationOrder".into(),
                        message: "invalid value for config `declarationOrder`".into(),
                    });
                    None
                }
            }),
            declaration_order_group_by: match &*get_value(
                &mut config,
                "declarationOrderGroupBy",
                "nonDeclaration".to_string(),
                &mut diagnostics,
            ) {
                "nonDeclaration" => DeclarationOrderGroupBy::NonDeclaration,
                "nonDeclarationAndEmptyLine" => DeclarationOrderGroupBy::NonDeclarationAndEmptyLine,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "declarationOrderGroupBy".into(),
                        message: "invalid value for config `declarationOrderGroupBy`".into(),
                    });
                    Default::default()
                }
            },
            single_line_block_threshold: get_nullable_value(
                &mut config,
                "singleLineBlockThreshold",
                &mut diagnostics,
            ),
            keyframe_selector_notation: get_nullable_value::<String>(
                &mut config,
                "keyframeSelectorNotation",
                &mut diagnostics,
            )
            .as_deref()
            .and_then(|value| match value {
                "keyword" => Some(KeyframeSelectorNotation::Keyword),
                "percentage" => Some(KeyframeSelectorNotation::Percentage),
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "keyframeSelectorNotation".into(),
                        message: "invalid value for config `keyframeSelectorNotation`".into(),
                    });
                    None
                }
            }),
            attr_value_quotes: match &*get_value(
                &mut config,
                "attrValueQuotes",
                "always".to_string(),
                &mut diagnostics,
            ) {
                "always" => AttrValueQuotes::Always,
                "ignore" => AttrValueQuotes::Ignore,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "attrValueQuotes".into(),
                        message: "invalid value for config `attrValueQuotes`".into(),
                    });
                    Default::default()
                }
            },
            prefer_single_line: get_value(&mut config, "preferSingleLine", false, &mut diagnostics),
            selectors_prefer_single_line: get_nullable_value(
                &mut config,
                "selectors.preferSingleLine",
                &mut diagnostics,
            ),
            function_args_prefer_single_line: get_nullable_value(
                &mut config,
                "functionArgs.preferSingleLine",
                &mut diagnostics,
            ),
            sass_content_at_rule_prefer_single_line: get_nullable_value(
                &mut config,
                "sassContentAtRule.preferSingleLine",
                &mut diagnostics,
            ),
            sass_include_at_rule_prefer_single_line: get_nullable_value(
                &mut config,
                "sassIncludeAtRule.preferSingleLine",
                &mut diagnostics,
            ),
            sass_map_prefer_single_line: get_nullable_value(
                &mut config,
                "sassMap.preferSingleLine",
                &mut diagnostics,
            ),
            sass_module_config_prefer_single_line: get_nullable_value(
                &mut config,
                "sassModuleConfig.preferSingleLine",
                &mut diagnostics,
            ),
            sass_params_prefer_single_line: get_nullable_value(
                &mut config,
                "sassParams.preferSingleLine",
                &mut diagnostics,
            ),
            less_import_options_prefer_single_line: get_nullable_value(
                &mut config,
                "lessImportOptions.preferSingleLine",
                &mut diagnostics,
            ),
            less_mixin_args_prefer_single_line: get_nullable_value(
                &mut config,
                "lessMixinArgs.preferSingleLine",
                &mut diagnostics,
            ),
            less_mixin_params_prefer_single_line: get_nullable_value(
                &mut config,
                "lessMixinParams.preferSingleLine",
                &mut diagnostics,
            ),
            single_line_top_level_declarations: get_value(
                &mut config,
                "singleLineTopLevelDeclarations",
                false,
                &mut diagnostics,
            ),
            font_family_names: match &*get_value(
                &mut config,
                "fontFamilyNames",
                "consistent".to_string(),
                &mut diagnostics,
            ) {
                "consistent" => FontFamilyNames::Consistent,
                "wrap" => FontFamilyNames::Wrap,
                _ => {
                    diagnostics.push(ConfigurationDiagnostic {
                        property_name: "fontFamilyNames".into(),
                        message: "invalid value for config `fontFamilyNames`".into(),
                    });
                    Default::default()
                }
            },
            nth_plus_spacing: get_value(&mut config, "nthPlusSpacing", false, &mut diagnostics),
            selector_override_comment_directive: get_value(
                &mut config,
                "selectorOverrideCommentDirective",
                "malva-selector-override".into(),
                &mut diagnostics,
            ),
            ignore_comment_directive: get_value(
                &mut config,
                "ignoreCommentDirective",
                "malva-ignore".into(),
                &mut diagnostics,
            ),
            ignore_file_comment_directive: get_value(
                &mut config,
                "ignoreFileCommentDirective",
                "dprint-ignore-file".into(),
                &mut diagnostics,
            ),
        },
    };

    diagnostics.extend(get_unknown_property_diagnostics(config));

    PluginResolveConfigurationResult {
        config: malva_config,
        diagnostics,
        file_matching: FileMatchingInfo {
            file_extensions: vec!["css".into(), "scss".into(), "sass".into(), "less".into()],
            file_names: vec![],
            additive: false,
        },
    }
}
