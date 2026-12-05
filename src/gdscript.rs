use std::net::Ipv4Addr;

use zed_extension_api::{
    self as zed,
    lsp::{Completion, CompletionKind, Symbol, SymbolKind},
    serde_json::{self, Value},
    CodeLabel, CodeLabelSpan, DebugAdapterBinary, DebugConfig, DebugRequest, DebugScenario,
    DebugTaskDefinition, LanguageServerId, Result, StartDebuggingRequestArguments,
    StartDebuggingRequestArgumentsRequest, TaskTemplate, TcpArguments, TcpArgumentsTemplate,
    Worktree,
};

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_LSP_PORT: u16 = 6005;
const DEFAULT_DAP_PORT: u16 = 6006;

struct GDScriptExtension;

impl zed::Extension for GDScriptExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        match language_server_id.as_ref() {
            "gdscript" => gdscript_language_server_command(worktree),
            "gdshader" => gdshader_language_server_command(worktree),
            other => Err(format!("Unsupported language server id: {other}")),
        }
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        let options =
            zed::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)
                .ok()
                .and_then(|settings| settings.initialization_options);
        Ok(options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        let settings =
            zed::settings::LspSettings::for_worktree(language_server_id.as_ref(), worktree)
                .ok()
                .and_then(|settings| settings.settings);
        Ok(settings)
    }

    fn label_for_completion(
        &self,
        language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        match language_server_id.as_ref() {
            "gdscript" => build_completion_label(&completion),
            "gdshader" => build_gdshader_completion_label(&completion),
            _ => None,
        }
    }

    fn label_for_symbol(
        &self,
        language_server_id: &LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        match language_server_id.as_ref() {
            "gdscript" => build_symbol_label(&symbol),
            "gdshader" => build_gdshader_symbol_label(&symbol),
            _ => None,
        }
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        _user_provided_debug_adapter_path: Option<String>,
        worktree: &Worktree,
    ) -> Result<DebugAdapterBinary, String> {
        let mut configuration = serde_json::from_str::<Value>(&config.config)
            .map_err(|e| format!("Error parsing Godot debug configuration: {e}"))?;

        let request = self.dap_request_kind(adapter_name, configuration.clone())?;

        if matches!(request, StartDebuggingRequestArgumentsRequest::Launch) {
            resolve_project_path(&mut configuration, &worktree.root_path());
        }

        let connection = parse_dap_connection(&configuration, config.tcp_connection)?;

        let serialized_config = serde_json::to_string(&configuration)
            .map_err(|e| format!("Error serializing Godot debug configuration: {e}"))?;

        Ok(DebugAdapterBinary {
            command: None,
            arguments: vec![],
            envs: Default::default(),
            cwd: None,
            connection: Some(connection),
            request_args: StartDebuggingRequestArguments {
                configuration: serialized_config,
                request,
            },
        })
    }

    fn dap_request_kind(
        &mut self,
        _adapter_name: String,
        value: Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest, String> {
        value
            .get("request")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "`request` was not specified".to_string())
            .and_then(|request| match request {
                "launch" => Ok(StartDebuggingRequestArgumentsRequest::Launch),
                "attach" => Ok(StartDebuggingRequestArgumentsRequest::Attach),
                _ => Err("`request` must be either `launch` or `attach`".to_string()),
            })
    }

    fn dap_config_to_scenario(&mut self, config: DebugConfig) -> Result<DebugScenario, String> {
        build_dap_scenario(config)
    }

    fn dap_locator_create_scenario(
        &mut self,
        _locator_name: String,
        build_task: TaskTemplate,
        resolved_label: String,
        debug_adapter_name: String,
    ) -> Option<DebugScenario> {
        locate_godot_debug_scenario(build_task, resolved_label, debug_adapter_name)
    }
}

zed::register_extension!(GDScriptExtension);

fn gdscript_language_server_command(worktree: &Worktree) -> Result<zed::Command> {
    let lsp_settings = zed::settings::LspSettings::for_worktree("gdscript", worktree).ok();

    let (explicit_path, explicit_args, env) = lsp_settings
        .as_ref()
        .and_then(|s| s.binary.as_ref())
        .map(|b| (b.path.clone(), b.arguments.clone(), b.env.clone()))
        .unwrap_or((None, None, None));

    let settings_ref = lsp_settings.as_ref().and_then(|s| s.settings.as_ref());
    let (host, port) = resolve_lsp_endpoint(settings_ref)?;
    let headless = resolve_headless_settings(settings_ref)?;
    let has_explicit_path = explicit_path.is_some();

    let (command, args) = if let Some(path) = explicit_path {
        let args = explicit_args.unwrap_or_else(|| vec![host.clone(), port.to_string()]);
        (path, args)
    } else {
        let (os, _) = zed::current_platform();
        let nc_path = if os == zed::Os::Windows {
            worktree.which("ncat").or_else(|| worktree.which("nc"))
        } else {
            worktree.which("nc").or_else(|| worktree.which("ncat"))
        };

        if let Some(path) = nc_path {
            let args = explicit_args.unwrap_or_else(|| vec![host.clone(), port.to_string()]);
            (path, args)
        } else if let Some(socat_path) = worktree.which("socat") {
            let args =
                explicit_args.unwrap_or_else(|| vec!["STDIO".into(), format!("TCP:{host}:{port}")]);
            (socat_path, args)
        } else {
            return Err(missing_tcp_bridge_error(os));
        }
    };

    // `binary.path` is a full user override; headless mode only wraps the built-in bridge.
    let (command, args) = match headless {
        Some(headless) if !has_explicit_path => {
            if zed::current_platform().0 == zed::Os::Windows {
                return Err(
                    "`lsp.gdscript.settings.headless` is not supported on Windows yet. \
                            Start the Godot editor and leave `headless` off."
                        .into(),
                );
            }
            let sh = worktree
                .which("sh")
                .ok_or("`sh` was not found on PATH; it is required for headless mode")?;
            let godot = headless
                .godot_path
                .clone()
                .or_else(|| worktree.which("godot"))
                .or_else(|| worktree.which("godot4"))
                .ok_or(
                    "Godot was not found on PATH. Set `lsp.gdscript.settings.godot_path` \
                     to the Godot executable (on macOS: /Applications/Godot.app/Contents/MacOS/Godot)",
                )?;
            let project = headless_project_path(headless.project.as_deref(), &worktree.root_path());
            build_headless_command(sh, &godot, &project, &host, port, command, args)
        }
        _ => (command, args),
    };

    Ok(zed::Command {
        command,
        args,
        env: env.unwrap_or_default().into_iter().collect(),
    })
}

fn gdshader_language_server_command(worktree: &Worktree) -> Result<zed::Command> {
    let lsp_settings = zed::settings::LspSettings::for_worktree("gdshader", worktree).ok();

    let (explicit_path, explicit_args, env) = lsp_settings
        .as_ref()
        .and_then(|s| s.binary.as_ref())
        .map(|b| (b.path.clone(), b.arguments.clone(), b.env.clone()))
        .unwrap_or((None, None, None));

    let detected_path = worktree
        .which("gdshader-lsp")
        .or_else(|| worktree.which("gdshader_lsp"));

    let (command, args) = resolve_gdshader_command(explicit_path, explicit_args, detected_path)?;

    Ok(zed::Command {
        command,
        args,
        env: env.unwrap_or_default().into_iter().collect(),
    })
}

/// Resolves the GDShader LSP binary and arguments from user settings or PATH detection.
/// gdshader-lsp listens on TCP unless it gets `--stdio`, so that is the default argument.
fn resolve_gdshader_command(
    explicit_path: Option<String>,
    explicit_args: Option<Vec<String>>,
    detected_path: Option<String>,
) -> Result<(String, Vec<String>), String> {
    let command = explicit_path.or(detected_path).ok_or_else(|| {
        "gdshader-lsp was not found on PATH. Download it from \
         https://github.com/Dead-Shrimp-Studio/gdshader-lsp-cpp/releases, put it on PATH as \
         `gdshader-lsp`, or set `lsp.gdshader.binary.path` in Zed settings."
            .to_string()
    })?;
    Ok((
        command,
        explicit_args.unwrap_or_else(|| vec!["--stdio".to_string()]),
    ))
}

/// Resolves the GDScript LSP host and port from optional Zed `lsp.gdscript.settings`.
fn resolve_lsp_endpoint(settings: Option<&Value>) -> Result<(String, u16), String> {
    let host = settings
        .and_then(|s| s.get("host"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_HOST)
        .to_string();

    let port = match settings.and_then(|s| s.get("port")) {
        Some(value) => parse_port(value, "lsp.gdscript.settings.port")?,
        None => DEFAULT_LSP_PORT,
    };

    Ok((host, port))
}

/// Opt-in headless language server: `lsp.gdscript.settings.headless = true`.
#[derive(Debug, Default, PartialEq)]
struct HeadlessSettings {
    godot_path: Option<String>,
    project: Option<String>,
}

/// Reads `headless`, `godot_path` and `project` from `lsp.gdscript.settings`.
/// Returns `None` unless `headless` is `true`.
fn resolve_headless_settings(settings: Option<&Value>) -> Result<Option<HeadlessSettings>, String> {
    let Some(settings) = settings else {
        return Ok(None);
    };
    match settings.get("headless") {
        None | Some(Value::Bool(false)) => return Ok(None),
        Some(Value::Bool(true)) => {}
        Some(_) => return Err("`lsp.gdscript.settings.headless` must be true or false".into()),
    }
    let string_setting = |key: &str| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Ok(Some(HeadlessSettings {
        godot_path: string_setting("godot_path"),
        project: string_setting("project"),
    }))
}

/// Resolves the Godot project directory for headless mode (default: workspace root).
fn headless_project_path(project: Option<&str>, worktree_root: &str) -> String {
    let mut config = serde_json::json!({ "project": project.unwrap_or("") });
    resolve_project_path(&mut config, worktree_root);
    config["project"]
        .as_str()
        .unwrap_or(worktree_root)
        .to_string()
}

/// Shell wrapper for headless mode: starts `godot --headless --editor --lsp-port` unless
/// something already listens on the port, waits for the port, then runs the stdio bridge.
/// The headless editor is stopped when the bridge exits.
const HEADLESS_SCRIPT: &str = r#"godot="$1"; project="$2"; host="$3"; port="$4"; shift 4
probe() {
  if command -v nc >/dev/null 2>&1; then nc -z "$host" "$port" >/dev/null 2>&1
  elif command -v ncat >/dev/null 2>&1; then ncat -z "$host" "$port" >/dev/null 2>&1
  else socat -u OPEN:/dev/null "TCP:$host:$port" >/dev/null 2>&1; fi
}
if ! probe; then
  "$godot" --headless --editor --path "$project" --lsp-port "$port" </dev/null >/dev/null 2>&1 &
  pid=$!
  trap 'kill "$pid" 2>/dev/null' EXIT
  trap 'exit 143' INT TERM HUP
  # Zed may SIGKILL this wrapper; the watchdog stops Godot once the wrapper is gone.
  wrapper=$$
  ( while kill -0 "$wrapper" 2>/dev/null; do sleep 1; done; kill "$pid" 2>/dev/null ) </dev/null >/dev/null 2>&1 &
  tries=0
  until probe; do
    if ! kill -0 "$pid" 2>/dev/null; then echo "Godot exited before its language server started" >&2; exit 1; fi
    tries=$((tries + 1))
    if [ "$tries" -ge 240 ]; then echo "Godot language server did not open $host:$port within 60s" >&2; exit 1; fi
    sleep 0.25
  done
fi
"$@""#;

fn build_headless_command(
    sh: String,
    godot: &str,
    project: &str,
    host: &str,
    port: u16,
    bridge: String,
    bridge_args: Vec<String>,
) -> (String, Vec<String>) {
    let mut args = vec![
        "-c".to_string(),
        HEADLESS_SCRIPT.to_string(),
        "godot-headless-lsp".to_string(),
        godot.to_string(),
        project.to_string(),
        host.to_string(),
        port.to_string(),
        bridge,
    ];
    args.extend(bridge_args);
    (sh, args)
}

fn missing_tcp_bridge_error(os: zed::Os) -> String {
    let hint = match os {
        zed::Os::Mac => "Install with: brew install netcat",
        zed::Os::Linux => "Install with: sudo apt install netcat-openbsd (or nmap-ncat / socat)",
        zed::Os::Windows => "Install Nmap (ncat) and ensure it is on your PATH",
    };
    format!("nc, ncat, or socat must be installed and available on your PATH. {hint}")
}

fn parse_port(value: &Value, field_name: &str) -> Result<u16, String> {
    let raw = value
        .as_u64()
        .ok_or_else(|| format!("`{field_name}` must be a positive integer between 1 and 65535"))?;
    if raw == 0 || raw > u16::MAX as u64 {
        return Err(format!(
            "`{field_name}` ({raw}) must be between 1 and 65535"
        ));
    }
    Ok(raw as u16)
}

fn parse_ipv4(raw: &str, field_name: &str) -> Result<Ipv4Addr, String> {
    if raw == "localhost" {
        return Ok(Ipv4Addr::LOCALHOST);
    }
    raw.parse::<Ipv4Addr>().map_err(|_| {
        format!("`{field_name}` ('{raw}') must be a valid IPv4 address or 'localhost'")
    })
}

/// Parses TCP connection settings for the Godot Debug Adapter, validating host and port.
fn parse_dap_connection(
    configuration: &Value,
    tcp_override: Option<TcpArgumentsTemplate>,
) -> Result<TcpArguments, String> {
    let host = if let Some(host_bits) = tcp_override.as_ref().and_then(|t| t.host) {
        host_bits
    } else if let Some(host_val) = configuration.get("host") {
        let host_str = host_val
            .as_str()
            .ok_or_else(|| "`host` must be a string IPv4 address".to_string())?;
        parse_ipv4(host_str, "host")?.to_bits()
    } else {
        Ipv4Addr::LOCALHOST.to_bits()
    };

    let port = if let Some(override_port) = tcp_override.as_ref().and_then(|t| t.port) {
        if override_port == 0 {
            return Err("`port` (0) must be between 1 and 65535".to_string());
        }
        override_port
    } else if let Some(port_val) = configuration.get("port") {
        parse_port(port_val, "port")?
    } else {
        DEFAULT_DAP_PORT
    };

    let timeout = tcp_override
        .and_then(|t| t.timeout)
        .or_else(|| configuration.get("timeout").and_then(|t| t.as_u64()));

    Ok(TcpArguments {
        host,
        port,
        timeout,
    })
}

/// Resolves a missing or relative `project` path against the Zed workspace root.
fn resolve_project_path(configuration: &mut Value, worktree_root: &str) {
    let Some(obj) = configuration.as_object_mut() else {
        return;
    };

    let trimmed_root = worktree_root.trim_end_matches(['/', '\\']);

    match obj.get("project").and_then(|v| v.as_str()) {
        None | Some("") => {
            if !trimmed_root.is_empty() {
                obj.insert("project".into(), Value::String(trimmed_root.to_string()));
            }
        }
        Some(project) => {
            let is_absolute = project.starts_with('/')
                || project.starts_with('\\')
                || (project.len() >= 2 && project.as_bytes()[1] == b':');
            if !is_absolute && !trimmed_root.is_empty() {
                let relative = project.trim_start_matches("./").trim_start_matches(".\\");
                let resolved = if relative.is_empty() || relative == "." {
                    trimmed_root.to_string()
                } else {
                    format!("{trimmed_root}/{relative}")
                };
                obj.insert("project".into(), Value::String(resolved));
            }
        }
    }
}

/// Converts a high-level Zed `DebugConfig` (from the New Debug Session UI) into a Godot `DebugScenario`.
fn build_dap_scenario(config: DebugConfig) -> Result<DebugScenario, String> {
    let mut json_config = serde_json::Map::new();

    match config.request {
        DebugRequest::Launch(launch) => {
            json_config.insert("request".into(), Value::String("launch".into()));

            if let Some(cwd) = launch.cwd.filter(|s| !s.trim().is_empty()) {
                json_config.insert("project".into(), Value::String(cwd));
            }

            let program = launch.program.trim();
            if !program.is_empty() {
                if program.ends_with(".tscn") || program.ends_with(".scn") {
                    json_config.insert("scene".into(), Value::String(program.to_string()));
                } else if !json_config.contains_key("project") {
                    json_config.insert("project".into(), Value::String(program.to_string()));
                }
            }

            if !launch.args.is_empty() {
                json_config.insert(
                    "playArgs".into(),
                    Value::Array(launch.args.into_iter().map(Value::String).collect()),
                );
            }
        }
        DebugRequest::Attach(_) => {
            json_config.insert("request".into(), Value::String("attach".into()));
        }
    }

    json_config.insert("host".into(), Value::String(DEFAULT_HOST.into()));
    json_config.insert("port".into(), Value::from(DEFAULT_DAP_PORT));

    let serialized = serde_json::to_string_pretty(&Value::Object(json_config))
        .map_err(|e| format!("Failed to serialize Godot debug scenario: {e}"))?;

    Ok(DebugScenario {
        label: config.label,
        adapter: config.adapter,
        build: None,
        config: serialized,
        tcp_connection: Some(TcpArgumentsTemplate {
            host: Some(Ipv4Addr::LOCALHOST.to_bits()),
            port: Some(DEFAULT_DAP_PORT),
            timeout: None,
        }),
    })
}

/// Translates a Zed task invoking Godot (e.g. `godot --path ... res://main.tscn`)
/// into a launchable Godot `DebugScenario`.
fn locate_godot_debug_scenario(
    task: TaskTemplate,
    resolved_label: String,
    debug_adapter_name: String,
) -> Option<DebugScenario> {
    if !debug_adapter_name.is_empty() && debug_adapter_name != "godot" {
        return None;
    }

    if !is_godot_command(&task.command) {
        return None;
    }

    let mut project = task.cwd.filter(|s| !s.trim().is_empty());
    let mut scene: Option<String> = None;
    let mut play_args: Vec<String> = Vec::new();

    let mut iter = task.args.into_iter();
    while let Some(arg) = iter.next() {
        if arg == "--path" {
            if let Some(path_val) = iter.next() {
                project = Some(path_val);
            }
        } else if let Some(path_val) = arg.strip_prefix("--path=") {
            if !path_val.is_empty() {
                project = Some(path_val.to_string());
            }
        } else if scene.is_none() && (arg.ends_with(".tscn") || arg.ends_with(".scn")) {
            scene = Some(arg);
        } else {
            play_args.push(arg);
        }
    }

    let mut json_config = serde_json::Map::new();
    json_config.insert("request".into(), Value::String("launch".into()));
    json_config.insert("host".into(), Value::String(DEFAULT_HOST.into()));
    json_config.insert("port".into(), Value::from(DEFAULT_DAP_PORT));

    if let Some(project_path) = project {
        json_config.insert("project".into(), Value::String(project_path));
    }
    if let Some(scene_path) = scene {
        json_config.insert("scene".into(), Value::String(scene_path));
    }
    if !play_args.is_empty() {
        json_config.insert(
            "playArgs".into(),
            Value::Array(play_args.into_iter().map(Value::String).collect()),
        );
    }

    let serialized = serde_json::to_string_pretty(&Value::Object(json_config)).ok()?;

    Some(DebugScenario {
        label: resolved_label,
        adapter: "godot".into(),
        build: None,
        config: serialized,
        tcp_connection: Some(TcpArgumentsTemplate {
            host: Some(Ipv4Addr::LOCALHOST.to_bits()),
            port: Some(DEFAULT_DAP_PORT),
            timeout: None,
        }),
    })
}

fn is_godot_command(command: &str) -> bool {
    let basename = command
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(command)
        .to_ascii_lowercase();
    let stem = basename.strip_suffix(".exe").unwrap_or(&basename);
    stem == "godot" || stem == "godot4" || stem.starts_with("godot_") || stem.starts_with("godot-")
}

/// Builds a syntax-highlighted `CodeLabel` for a GDScript LSP completion item.
fn build_completion_label(completion: &Completion) -> Option<CodeLabel> {
    let name = completion.label.as_str();
    if name.is_empty() {
        return None;
    }

    let detail = completion
        .detail
        .as_deref()
        .or_else(|| {
            completion
                .label_details
                .as_ref()
                .and_then(|d| d.detail.as_deref())
        })
        .map(str::trim)
        .filter(|d| !d.is_empty());

    let (code, name_start, name_end, filter_end) = match completion.kind? {
        CompletionKind::Function | CompletionKind::Method | CompletionKind::Constructor => {
            let prefix = "func ";
            let (code, display_len) = if name.contains('(') {
                (format!("{prefix}{name}"), name.len())
            } else {
                (format!("{prefix}{name}()"), name.len())
            };
            let filter_len = name.find('(').unwrap_or(name.len());
            (code, prefix.len(), prefix.len() + display_len, filter_len)
        }
        CompletionKind::Class
        | CompletionKind::Struct
        | CompletionKind::Interface
        | CompletionKind::Module => {
            let prefix = "class ";
            let code = format!("{prefix}{name}");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Enum => {
            let prefix = "enum ";
            let code = format!("{prefix}{name}");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Constant | CompletionKind::EnumMember => {
            let prefix = "const ";
            let code = format!("{prefix}{name} = 0");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Variable | CompletionKind::Property | CompletionKind::Field => {
            let prefix = "var ";
            let code = format!("{prefix}{name}");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Event => {
            let prefix = "signal ";
            let code = format!("{prefix}{name}");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Keyword => (name.to_string(), 0, name.len(), name.len()),
        _ => return None,
    };

    let mut spans = vec![CodeLabelSpan::code_range(name_start..name_end)];

    if let Some(detail_text) = detail {
        spans.push(CodeLabelSpan::literal(" ", None));
        spans.push(CodeLabelSpan::literal(
            detail_text,
            Some("comment".to_string()),
        ));
    }

    Some(CodeLabel {
        code,
        spans,
        filter_range: (0..filter_end).into(),
    })
}

/// Builds a syntax-highlighted `CodeLabel` for a GDScript document/workspace symbol.
fn build_symbol_label(symbol: &Symbol) -> Option<CodeLabel> {
    let name = symbol.name.as_str();
    if name.is_empty() {
        return None;
    }

    let (prefix, suffix) = match symbol.kind {
        SymbolKind::Function | SymbolKind::Method | SymbolKind::Constructor => ("func ", "()"),
        SymbolKind::Class
        | SymbolKind::Struct
        | SymbolKind::Interface
        | SymbolKind::Module
        | SymbolKind::Namespace => ("class ", ""),
        SymbolKind::Enum => ("enum ", ""),
        SymbolKind::Constant | SymbolKind::EnumMember => ("const ", " = 0"),
        SymbolKind::Variable | SymbolKind::Property | SymbolKind::Field => ("var ", ""),
        SymbolKind::Event => ("signal ", ""),
        _ => return None,
    };

    let code = format!("{prefix}{name}{suffix}");
    let display_end = prefix.len() + name.len();

    Some(CodeLabel {
        code,
        spans: vec![CodeLabelSpan::code_range(0..display_end)],
        filter_range: (prefix.len()..display_end).into(),
    })
}

/// Builds a syntax-highlighted `CodeLabel` for a GDShader LSP completion item.
fn build_gdshader_completion_label(completion: &Completion) -> Option<CodeLabel> {
    let name = completion.label.as_str();
    if name.is_empty() {
        return None;
    }

    let detail = completion
        .detail
        .as_deref()
        .or_else(|| {
            completion
                .label_details
                .as_ref()
                .and_then(|d| d.detail.as_deref())
        })
        .map(str::trim)
        .filter(|d| !d.is_empty());

    let (code, name_start, name_end, filter_end) = match completion.kind? {
        CompletionKind::Function | CompletionKind::Method | CompletionKind::Constructor => {
            let prefix = "void ";
            let code = if name.contains('(') {
                format!("{prefix}{name} {{}}")
            } else {
                format!("{prefix}{name}() {{}}")
            };
            let filter_len = name.find('(').unwrap_or(name.len());
            (code, prefix.len(), prefix.len() + name.len(), filter_len)
        }
        CompletionKind::Struct | CompletionKind::Class => {
            let prefix = "struct ";
            let code = format!("{prefix}{name} {{}};");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Constant => {
            let prefix = "const int ";
            let code = format!("{prefix}{name} = 0;");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Variable | CompletionKind::Property | CompletionKind::Field => {
            let prefix = "uniform float ";
            let code = format!("{prefix}{name};");
            (code, prefix.len(), prefix.len() + name.len(), name.len())
        }
        CompletionKind::Keyword => (name.to_string(), 0, name.len(), name.len()),
        _ => return None,
    };

    let mut spans = vec![CodeLabelSpan::code_range(name_start..name_end)];
    if let Some(detail_text) = detail {
        spans.push(CodeLabelSpan::literal(" ", None));
        spans.push(CodeLabelSpan::literal(
            detail_text,
            Some("comment".to_string()),
        ));
    }

    Some(CodeLabel {
        code,
        spans,
        filter_range: (0..filter_end).into(),
    })
}

/// Builds a syntax-highlighted `CodeLabel` for a GDShader document/workspace symbol.
fn build_gdshader_symbol_label(symbol: &Symbol) -> Option<CodeLabel> {
    let name = symbol.name.as_str();
    if name.is_empty() {
        return None;
    }

    let (prefix, suffix) = match symbol.kind {
        SymbolKind::Function | SymbolKind::Method => ("void ", "() {}"),
        SymbolKind::Struct | SymbolKind::Class => ("struct ", " {};"),
        SymbolKind::Constant => ("const int ", " = 0;"),
        SymbolKind::Variable | SymbolKind::Property | SymbolKind::Field => ("uniform float ", ";"),
        _ => return None,
    };

    let code = format!("{prefix}{name}{suffix}");
    let display_end = prefix.len() + name.len();

    Some(CodeLabel {
        code,
        spans: vec![CodeLabelSpan::code_range(0..display_end)],
        filter_range: (prefix.len()..display_end).into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use zed_extension_api::{serde_json::json, AttachRequest, Extension, LaunchRequest};

    fn ext() -> GDScriptExtension {
        GDScriptExtension
    }

    // --- DAP request kind tests ---

    #[test]
    fn dap_request_launch() {
        let mut e = ext();
        let v = json!({"request": "launch"});
        assert!(matches!(
            e.dap_request_kind("godot".into(), v),
            Ok(StartDebuggingRequestArgumentsRequest::Launch)
        ));
    }

    #[test]
    fn dap_request_attach() {
        let mut e = ext();
        let v = json!({"request": "attach"});
        assert!(matches!(
            e.dap_request_kind("godot".into(), v),
            Ok(StartDebuggingRequestArgumentsRequest::Attach)
        ));
    }

    #[test]
    fn dap_request_invalid_value() {
        let mut e = ext();
        let v = json!({"request": "step"});
        assert!(e.dap_request_kind("godot".into(), v).is_err());
    }

    #[test]
    fn dap_request_missing_key() {
        let mut e = ext();
        let v = json!({"host": "127.0.0.1"});
        assert!(e.dap_request_kind("godot".into(), v).is_err());
    }

    // --- LSP endpoint resolution tests ---

    #[test]
    fn lsp_endpoint_defaults() {
        let (host, port) = resolve_lsp_endpoint(None).unwrap();
        assert_eq!(host, "127.0.0.1");
        assert_eq!(port, 6005);
    }

    #[test]
    fn lsp_endpoint_custom_settings() {
        let settings = json!({"host": "192.168.1.10", "port": 6008});
        let (host, port) = resolve_lsp_endpoint(Some(&settings)).unwrap();
        assert_eq!(host, "192.168.1.10");
        assert_eq!(port, 6008);
    }

    #[test]
    fn lsp_endpoint_rejects_invalid_port() {
        let zero = json!({"port": 0});
        assert!(resolve_lsp_endpoint(Some(&zero)).is_err());

        let overflow = json!({"port": 70000});
        assert!(resolve_lsp_endpoint(Some(&overflow)).is_err());
    }

    // --- Headless language server tests ---

    #[test]
    fn headless_off_by_default() {
        assert_eq!(resolve_headless_settings(None), Ok(None));
        assert_eq!(
            resolve_headless_settings(Some(&json!({"port": 6005}))),
            Ok(None)
        );
        assert_eq!(
            resolve_headless_settings(Some(&json!({"headless": false}))),
            Ok(None)
        );
    }

    #[test]
    fn headless_reads_godot_path_and_project() {
        let cfg = json!({"headless": true, "godot_path": " /opt/godot ", "project": "game"});
        assert_eq!(
            resolve_headless_settings(Some(&cfg)),
            Ok(Some(HeadlessSettings {
                godot_path: Some("/opt/godot".into()),
                project: Some("game".into()),
            }))
        );
        assert!(resolve_headless_settings(Some(&json!({"headless": "yes"}))).is_err());
    }

    #[test]
    fn headless_project_resolves_against_root() {
        assert_eq!(headless_project_path(None, "/ws/"), "/ws");
        assert_eq!(headless_project_path(Some("./game"), "/ws"), "/ws/game");
        assert_eq!(headless_project_path(Some("/abs/game"), "/ws"), "/abs/game");
    }

    #[test]
    fn headless_command_wraps_bridge() {
        let (cmd, args) = build_headless_command(
            "/bin/sh".into(),
            "/opt/godot",
            "/ws",
            "127.0.0.1",
            6005,
            "/usr/bin/nc".into(),
            vec!["127.0.0.1".into(), "6005".into()],
        );
        assert_eq!(cmd, "/bin/sh");
        assert_eq!(args[0], "-c");
        assert_eq!(args[1], HEADLESS_SCRIPT);
        assert_eq!(
            &args[2..],
            &[
                "godot-headless-lsp",
                "/opt/godot",
                "/ws",
                "127.0.0.1",
                "6005",
                "/usr/bin/nc",
                "127.0.0.1",
                "6005"
            ]
        );
    }

    // --- DAP connection parsing tests ---

    #[test]
    fn dap_connection_defaults() {
        let cfg = json!({"request": "launch"});
        let tcp = parse_dap_connection(&cfg, None).unwrap();
        assert_eq!(tcp.host, Ipv4Addr::LOCALHOST.to_bits());
        assert_eq!(tcp.port, 6006);
        assert_eq!(tcp.timeout, None);
    }

    #[test]
    fn dap_connection_custom_and_localhost() {
        let cfg = json!({"request": "attach", "host": "localhost", "port": 6010, "timeout": 5000});
        let tcp = parse_dap_connection(&cfg, None).unwrap();
        assert_eq!(tcp.host, Ipv4Addr::LOCALHOST.to_bits());
        assert_eq!(tcp.port, 6010);
        assert_eq!(tcp.timeout, Some(5000));
    }

    #[test]
    fn dap_connection_rejects_invalid_host_or_port() {
        let bad_host = json!({"request": "attach", "host": "not-an-ip"});
        assert!(parse_dap_connection(&bad_host, None).is_err());

        let bad_port = json!({"request": "attach", "port": 99999});
        assert!(parse_dap_connection(&bad_port, None).is_err());

        let zero_port = json!({"request": "attach", "port": 0});
        assert!(parse_dap_connection(&zero_port, None).is_err());
    }

    #[test]
    fn dap_connection_respects_tcp_override() {
        let cfg = json!({"request": "attach", "port": 6006});
        let override_tpl = TcpArgumentsTemplate {
            host: Some(Ipv4Addr::new(10, 0, 0, 2).to_bits()),
            port: Some(7007),
            timeout: Some(2500),
        };
        let tcp = parse_dap_connection(&cfg, Some(override_tpl)).unwrap();
        assert_eq!(tcp.host, Ipv4Addr::new(10, 0, 0, 2).to_bits());
        assert_eq!(tcp.port, 7007);
        assert_eq!(tcp.timeout, Some(2500));
    }

    // --- Project path resolution tests ---

    #[test]
    fn project_path_defaults_to_worktree_root() {
        let mut cfg = json!({"request": "launch"});
        resolve_project_path(&mut cfg, "/workspace/my-game/");
        assert_eq!(cfg["project"], "/workspace/my-game");
    }

    #[test]
    fn project_path_resolves_relative_subfolder() {
        let mut cfg = json!({"request": "launch", "project": "./client"});
        resolve_project_path(&mut cfg, "/workspace/monorepo");
        assert_eq!(cfg["project"], "/workspace/monorepo/client");
    }

    #[test]
    fn project_path_preserves_absolute_path() {
        let mut cfg = json!({"request": "launch", "project": "/other/godot-project"});
        resolve_project_path(&mut cfg, "/workspace/monorepo");
        assert_eq!(cfg["project"], "/other/godot-project");
    }

    // --- DAP scenario conversion tests ---

    #[test]
    fn dap_scenario_launch_with_scene_and_args() {
        let mut e = ext();
        let scenario = e
            .dap_config_to_scenario(DebugConfig {
                label: "Run Level 1".into(),
                adapter: "godot".into(),
                request: DebugRequest::Launch(LaunchRequest {
                    program: "res://scenes/level1.tscn".into(),
                    cwd: Some("/workspace/game".into()),
                    args: vec!["--verbose".into()],
                    envs: vec![],
                }),
                stop_on_entry: None,
            })
            .unwrap();

        assert_eq!(scenario.label, "Run Level 1");
        assert_eq!(scenario.adapter, "godot");
        let parsed: Value = serde_json::from_str(&scenario.config).unwrap();
        assert_eq!(parsed["request"], "launch");
        assert_eq!(parsed["project"], "/workspace/game");
        assert_eq!(parsed["scene"], "res://scenes/level1.tscn");
        assert_eq!(parsed["playArgs"], json!(["--verbose"]));
        assert_eq!(parsed["port"], 6006);
    }

    #[test]
    fn dap_scenario_attach() {
        let mut e = ext();
        let scenario = e
            .dap_config_to_scenario(DebugConfig {
                label: "Attach Godot".into(),
                adapter: "godot".into(),
                request: DebugRequest::Attach(AttachRequest { process_id: None }),
                stop_on_entry: None,
            })
            .unwrap();

        let parsed: Value = serde_json::from_str(&scenario.config).unwrap();
        assert_eq!(parsed["request"], "attach");
        assert_eq!(parsed["host"], "127.0.0.1");
        assert_eq!(parsed["port"], 6006);
    }

    // --- Completion & symbol label tests ---

    #[test]
    fn completion_label_function_with_detail() {
        let completion = Completion {
            label: "move_and_slide".into(),
            label_details: None,
            detail: Some("-> bool".into()),
            kind: Some(CompletionKind::Method),
            insert_text_format: None,
        };
        let label = build_completion_label(&completion).unwrap();
        assert_eq!(label.code, "func move_and_slide()");
        assert_eq!(label.spans.len(), 3);
        assert_eq!(label.filter_range.start, 0);
        assert_eq!(label.filter_range.end, "move_and_slide".len() as u32);
    }

    #[test]
    fn completion_label_signal() {
        let completion = Completion {
            label: "health_changed".into(),
            label_details: None,
            detail: None,
            kind: Some(CompletionKind::Event),
            insert_text_format: None,
        };
        let label = build_completion_label(&completion).unwrap();
        assert_eq!(label.code, "signal health_changed");
        assert_eq!(label.spans.len(), 1);
    }

    #[test]
    fn completion_label_ignores_empty() {
        let completion = Completion {
            label: "".into(),
            label_details: None,
            detail: None,
            kind: Some(CompletionKind::Function),
            insert_text_format: None,
        };
        assert!(build_completion_label(&completion).is_none());
    }

    #[test]
    fn symbol_label_formats_all_core_kinds() {
        let func = build_symbol_label(&Symbol {
            kind: SymbolKind::Function,
            name: "_physics_process".into(),
        })
        .unwrap();
        assert_eq!(func.code, "func _physics_process()");
        assert_eq!(func.filter_range.start, 5);

        let class = build_symbol_label(&Symbol {
            kind: SymbolKind::Class,
            name: "Player".into(),
        })
        .unwrap();
        assert_eq!(class.code, "class Player");

        let signal = build_symbol_label(&Symbol {
            kind: SymbolKind::Event,
            name: "died".into(),
        })
        .unwrap();
        assert_eq!(signal.code, "signal died");

        let constant = build_symbol_label(&Symbol {
            kind: SymbolKind::Constant,
            name: "MAX_SPEED".into(),
        })
        .unwrap();
        assert_eq!(constant.code, "const MAX_SPEED = 0");
    }

    #[test]
    fn completion_label_function_already_has_parens() {
        let with_empty_parens = Completion {
            label: "move_and_slide()".into(),
            label_details: None,
            detail: Some("-> bool".into()),
            kind: Some(CompletionKind::Method),
            insert_text_format: None,
        };
        let label = build_completion_label(&with_empty_parens).unwrap();
        assert_eq!(label.code, "func move_and_slide()");
        assert_eq!(label.filter_range.start, 0);
        assert_eq!(label.filter_range.end, "move_and_slide".len() as u32);

        let with_params = Completion {
            label: "clamp(value, min, max)".into(),
            label_details: None,
            detail: None,
            kind: Some(CompletionKind::Function),
            insert_text_format: None,
        };
        let label2 = build_completion_label(&with_params).unwrap();
        assert_eq!(label2.code, "func clamp(value, min, max)");
        assert_eq!(label2.filter_range.end, "clamp".len() as u32);
    }

    // --- DAP locator tests ---

    #[test]
    fn dap_locator_matches_godot_task_with_path_and_scene() {
        let mut e = ext();
        let scenario = e
            .dap_locator_create_scenario(
                "godot".into(),
                TaskTemplate {
                    label: "Run Godot".into(),
                    command: "/opt/homebrew/bin/godot".into(),
                    args: vec![
                        "--path".into(),
                        "/workspace/game".into(),
                        "res://main.tscn".into(),
                        "--verbose".into(),
                    ],
                    env: vec![],
                    cwd: Some("/workspace".into()),
                },
                "Run Godot".into(),
                "godot".into(),
            )
            .unwrap();

        assert_eq!(scenario.adapter, "godot");
        assert!(scenario.build.is_none());
        let parsed: Value = serde_json::from_str(&scenario.config).unwrap();
        assert_eq!(parsed["request"], "launch");
        assert_eq!(parsed["project"], "/workspace/game");
        assert_eq!(parsed["scene"], "res://main.tscn");
        assert_eq!(parsed["playArgs"], json!(["--verbose"]));
    }

    #[test]
    fn dap_locator_matches_godot_task_with_cwd_only() {
        let mut e = ext();
        let scenario = e
            .dap_locator_create_scenario(
                "godot".into(),
                TaskTemplate {
                    label: "Play".into(),
                    command: "godot4.exe".into(),
                    args: vec![],
                    env: vec![],
                    cwd: Some("C:\\dev\\my-game".into()),
                },
                "Play".into(),
                "godot".into(),
            )
            .unwrap();

        let parsed: Value = serde_json::from_str(&scenario.config).unwrap();
        assert_eq!(parsed["project"], "C:\\dev\\my-game");
        assert!(parsed.get("scene").is_none());
        assert!(parsed.get("playArgs").is_none());
    }

    #[test]
    fn dap_locator_ignores_non_godot_tasks_and_adapters() {
        let mut e = ext();
        assert!(e
            .dap_locator_create_scenario(
                "godot".into(),
                TaskTemplate {
                    label: "Cargo".into(),
                    command: "cargo".into(),
                    args: vec!["run".into()],
                    env: vec![],
                    cwd: None,
                },
                "Cargo".into(),
                "godot".into(),
            )
            .is_none());

        assert!(e
            .dap_locator_create_scenario(
                "godot".into(),
                TaskTemplate {
                    label: "Godot".into(),
                    command: "godot".into(),
                    args: vec![],
                    env: vec![],
                    cwd: None,
                },
                "Godot".into(),
                "lldb".into(),
            )
            .is_none());
    }

    // --- GDShader LSP resolution tests ---

    #[test]
    fn gdshader_lsp_prefers_explicit_path_and_args() {
        let (cmd, args) = resolve_gdshader_command(
            Some("/custom/gdshader-lsp".into()),
            Some(vec!["--stdio".into()]),
            Some("/usr/local/bin/gdshader-lsp".into()),
        )
        .unwrap();
        assert_eq!(cmd, "/custom/gdshader-lsp");
        assert_eq!(args, vec!["--stdio"]);
    }

    #[test]
    fn gdshader_lsp_falls_back_to_detected_binary() {
        let (cmd, args) =
            resolve_gdshader_command(None, None, Some("/opt/homebrew/bin/gdshader-lsp".into()))
                .unwrap();
        assert_eq!(cmd, "/opt/homebrew/bin/gdshader-lsp");
        assert_eq!(args, vec!["--stdio"]);
    }

    #[test]
    fn gdshader_lsp_errors_when_missing() {
        let err = resolve_gdshader_command(None, None, None).unwrap_err();
        assert!(err.contains("gdshader-lsp"));
    }

    #[test]
    fn gdshader_completion_and_symbol_labels() {
        let comp = build_gdshader_completion_label(&Completion {
            label: "fragment".into(),
            label_details: None,
            detail: Some("void fragment()".into()),
            kind: Some(CompletionKind::Function),
            insert_text_format: None,
        })
        .unwrap();
        assert_eq!(comp.code, "void fragment() {}");
        assert_eq!(comp.spans.len(), 3);
        assert_eq!(comp.filter_range.end, "fragment".len() as u32);

        let sym = build_gdshader_symbol_label(&Symbol {
            kind: SymbolKind::Struct,
            name: "LightData".into(),
        })
        .unwrap();
        assert_eq!(sym.code, "struct LightData {};");
        assert_eq!(sym.filter_range.start, "struct ".len() as u32);
    }
}
