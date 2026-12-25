use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use tempfile::TempDir;
use tiny_http::{Header, Response, Server, StatusCode};

fn start_fixture_server() -> (String, mpsc::Sender<()>, Arc<AtomicUsize>) {
    let server = Server::http("127.0.0.1:0").unwrap();
    let address = format!("http://{}/api/v3", server.server_addr());
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let request_count = Arc::new(AtomicUsize::new(0));
    let request_count_for_thread = Arc::clone(&request_count);

    thread::spawn(move || serve(server, stop_rx, request_count_for_thread));
    (address, stop_tx, request_count)
}

fn serve(server: Server, stop_rx: Receiver<()>, request_count: Arc<AtomicUsize>) {
    loop {
        if stop_rx.try_recv().is_ok() {
            break;
        }

        match server.recv_timeout(Duration::from_millis(50)) {
            Ok(Some(request)) => {
                request_count.fetch_add(1, Ordering::SeqCst);
                let url = request.url().to_string();
                let response = match url.as_str() {
                    path if path.starts_with("/api/v3/search/repositories")
                        && path.contains("q=empty+repo") =>
                    {
                        json_response(
                            200,
                            r#"{
                              "total_count": 1,
                              "items": [
                                {
                                  "name": "empty",
                                  "full_name": "example/empty",
                                  "html_url": "https://example.test/example/empty",
                                  "description": "An empty repository fixture",
                                  "stargazers_count": 1,
                                  "forks_count": 0,
                                  "language": "Rust",
                                  "topics": [],
                                  "license": null,
                                  "created_at": "2024-01-10T00:00:00Z",
                                  "updated_at": "2026-04-20T00:00:00Z",
                                  "pushed_at": "2026-04-19T00:00:00Z",
                                  "archived": false,
                                  "is_template": false,
                                  "fork": false,
                                  "open_issues_count": 0,
                                  "owner": { "login": "example" }
                                }
                              ]
                            }"#,
                        )
                    }
                    path if path.starts_with("/api/v3/search/repositories") => json_response(
                        200,
                        r#"{
                          "total_count": 1,
                          "items": [
                            {
                              "name": "rocket",
                              "full_name": "example/rocket",
                              "html_url": "https://example.test/example/rocket",
                              "description": "A fast Rust CLI search tool",
                              "stargazers_count": 420,
                              "forks_count": 32,
                              "language": "Rust",
                              "topics": ["cli", "search"],
                              "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
                              "created_at": "2024-01-10T00:00:00Z",
                              "updated_at": "2026-04-20T00:00:00Z",
                              "pushed_at": "2026-04-19T00:00:00Z",
                              "archived": false,
                              "is_template": false,
                              "fork": false,
                              "open_issues_count": 4,
                              "owner": { "login": "example" }
                            }
                          ]
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket" => json_response(
                        200,
                        r#"{
                          "name": "rocket",
                          "full_name": "example/rocket",
                          "html_url": "https://example.test/example/rocket",
                          "description": "A fast Rust CLI search tool",
                          "stargazers_count": 420,
                          "forks_count": 32,
                          "language": "Rust",
                          "topics": ["cli", "search", "readme"],
                          "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
                          "created_at": "2024-01-10T00:00:00Z",
                          "updated_at": "2026-04-20T00:00:00Z",
                          "pushed_at": "2026-04-19T00:00:00Z",
                          "archived": false,
                          "is_template": false,
                          "fork": false,
                          "default_branch": "main",
                          "open_issues_count": 4,
                          "owner": { "login": "example" }
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket/git/trees/main?recursive=1" => json_response(
                        200,
                        r#"{
                          "truncated": false,
                          "tree": [
                            { "path": "README.md", "type": "blob", "size": 12 },
                            { "path": "src", "type": "tree" },
                            { "path": "src/lib.rs", "type": "blob", "size": 78 },
                            { "path": "tests", "type": "tree" },
                            { "path": "tests/cli.rs", "type": "blob", "size": 21 }
                          ]
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket/contents/src/lib.rs?ref=main" => json_response(
                        200,
                        r#"{
                          "encoding": "base64",
                          "content": "cHViIGZuIHJ1bigpIHsKICAgIGxldCBjb21tYW5kID0gImdpdHF1YXJyeSI7CiAgICBwcmludGxuISgie2NvbW1hbmR9Iik7Cn0K"
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket/contributors?per_page=1&anon=1" => {
                        json_response(200, r#"[{"login":"a"},{"login":"b"},{"login":"c"}]"#)
                    }
                    "/api/v3/repos/example/big" => json_response(
                        200,
                        r#"{
                          "name": "big",
                          "full_name": "example/big",
                          "html_url": "https://example.test/example/big",
                          "description": "A bigger Rust CLI search tool",
                          "stargazers_count": 999,
                          "forks_count": 88,
                          "language": "Rust",
                          "topics": ["cli", "search"],
                          "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
                          "created_at": "2024-01-10T00:00:00Z",
                          "updated_at": "2026-04-20T00:00:00Z",
                          "pushed_at": "2026-04-19T00:00:00Z",
                          "archived": false,
                          "is_template": false,
                          "fork": false,
                          "open_issues_count": 4,
                          "owner": { "login": "example" }
                        }"#,
                    ),
                    "/api/v3/repos/example/big/contributors?per_page=1&anon=1" => {
                        linked_json_response(
                            200,
                            r#"[{"login":"a"}]"#,
                            "<http://127.0.0.1/api/v3/repos/example/big/contributors?per_page=1&anon=1&page=2>; rel=\"next\", <http://127.0.0.1/api/v3/repos/example/big/contributors?per_page=1&anon=1&page=37>; rel=\"last\"",
                        )
                    }
                    "/api/v3/repos/example/empty" => json_response(
                        200,
                        r#"{
                          "name": "empty",
                          "full_name": "example/empty",
                          "html_url": "https://example.test/example/empty",
                          "description": "An empty repository fixture",
                          "stargazers_count": 1,
                          "forks_count": 0,
                          "language": "Rust",
                          "topics": [],
                          "license": null,
                          "created_at": "2024-01-10T00:00:00Z",
                          "updated_at": "2026-04-20T00:00:00Z",
                          "pushed_at": "2026-04-19T00:00:00Z",
                          "archived": false,
                          "is_template": false,
                          "fork": false,
                          "open_issues_count": 0,
                          "owner": { "login": "example" }
                        }"#,
                    ),
                    "/api/v3/repos/example/empty/contributors?per_page=1&anon=1" => {
                        raw_response(204, "")
                    }
                    "/api/v3/repos/example/huge" => json_response(
                        200,
                        r#"{
                          "name": "huge",
                          "full_name": "example/huge",
                          "html_url": "https://example.test/example/huge",
                          "description": "A huge Rust CLI search tool",
                          "stargazers_count": 1000,
                          "forks_count": 99,
                          "language": "Rust",
                          "topics": ["cli", "search"],
                          "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
                          "created_at": "2024-01-10T00:00:00Z",
                          "updated_at": "2026-04-20T00:00:00Z",
                          "pushed_at": "2026-04-19T00:00:00Z",
                          "archived": false,
                          "is_template": false,
                          "fork": false,
                          "open_issues_count": 4,
                          "owner": { "login": "example" }
                        }"#,
                    ),
                    "/api/v3/repos/example/huge/contributors?per_page=1&anon=1" => json_response(
                        403,
                        r#"{
                          "message": "The history or contributor list is too large to list contributors for this repository via the API."
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket/releases/latest" => json_response(
                        200,
                        r#"{
                          "tag_name": "v1.2.3",
                          "name": "v1.2.3",
                          "published_at": "2026-04-18T00:00:00Z",
                          "html_url": "https://example.test/example/rocket/releases/v1.2.3"
                        }"#,
                    ),
                    "/api/v3/repos/example/rocket/readme" => {
                        raw_response(200, "# Rocket\n\nRust CLI README fixture.\n")
                    }
                    "/api/v3/user" => json_response(200, r#"{"login":"fixture-user"}"#),
                    _ => raw_response(404, ""),
                };

                request.respond(response).unwrap();
            }
            Ok(None) => continue,
            Err(_) => break,
        }
    }
}

fn json_response(status: u16, body: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let header = Header::from_bytes("Content-Type", "application/json").unwrap();
    Response::from_string(body.to_string())
        .with_status_code(StatusCode(status))
        .with_header(header)
}

fn raw_response(status: u16, body: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let header = Header::from_bytes("Content-Type", "text/plain; charset=utf-8").unwrap();
    Response::from_string(body.to_string())
        .with_status_code(StatusCode(status))
        .with_header(header)
}

fn linked_json_response(status: u16, body: &str, link: &str) -> Response<std::io::Cursor<Vec<u8>>> {
    let content_type = Header::from_bytes("Content-Type", "application/json").unwrap();
    let link_header = Header::from_bytes("Link", link).unwrap();
    Response::from_string(body.to_string())
        .with_status_code(StatusCode(status))
        .with_header(content_type)
        .with_header(link_header)
}

fn base_command(temp: &TempDir, host: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gitquarry"));
    command.env("GITQUARRY_TOKEN", "fixture-token");
    command.env("GITQUARRY_CONFIG_DIR", temp.path());
    command.arg("--host").arg(host);
    command
}

fn bare_command(temp: &TempDir, host: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gitquarry"));
    command.env("GITQUARRY_CONFIG_DIR", temp.path());
    command.arg("--host").arg(host);
    command
}

fn local_command(temp: &TempDir) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gitquarry"));
    command.env("GITQUARRY_CONFIG_DIR", temp.path());
    command
}

fn mcp_meta() -> serde_json::Value {
    serde_json::json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {
            "name": "gitquarry-test",
            "version": "1.0.0"
        }
    })
}

fn host_key(host: &str) -> String {
    host.trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches("/api/v3")
        .to_string()
}

#[cfg(unix)]
fn fake_opensrc(temp: &TempDir, script: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let path = temp.path().join("opensrc");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(windows)]
fn fake_opensrc(temp: &TempDir, script: &str) -> PathBuf {
    let path = temp.path().join("opensrc.cmd");
    fs::write(&path, script).unwrap();
    path
}

fn successful_opensrc_script() -> &'static str {
    if cfg!(windows) {
        r#"@echo off
if not "%~1"=="path" exit /b 11
if not "%~2"=="--cwd" exit /b 12
if not "%~3"=="%GITQUARRY_FAKE_CWD%" exit /b 13
if not "%~4"=="--verbose" exit /b 14
if not "%~5"=="%GITQUARRY_FAKE_SPEC%" exit /b 15
echo fetching fixture 1>&2
echo %GITQUARRY_FAKE_PATH%
"#
    } else {
        r#"#!/bin/sh
if [ "$1" != "path" ]; then exit 11; fi
if [ "$2" != "--cwd" ]; then exit 12; fi
if [ "$3" != "$GITQUARRY_FAKE_CWD" ]; then exit 13; fi
if [ "$4" != "--verbose" ]; then exit 14; fi
if [ "$5" != "$GITQUARRY_FAKE_SPEC" ]; then exit 15; fi
printf '%s\n' 'fetching fixture' >&2
printf '%s\n' "$GITQUARRY_FAKE_PATH"
"#
    }
}

fn failing_opensrc_script() -> &'static str {
    if cfg!(windows) {
        r#"@echo off
echo fixture failure 1>&2
exit /b 7
"#
    } else {
        r#"#!/bin/sh
printf '%s\n' 'fixture failure' >&2
exit 7
"#
    }
}

fn display_path(path: &Path) -> String {
    path.display().to_string()
}

#[test]
fn search_json_includes_readme_enrichment() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust cli",
            "--mode",
            "discover",
            "--format",
            "json",
            "--readme",
            "--rank",
            "blended",
            "--concurrency",
            "2",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["items"][0]["full_name"], "example/rocket");
    assert_eq!(
        payload["items"][0]["readme"],
        "# Rocket\n\nRust CLI README fixture.\n"
    );
    assert_eq!(payload["items"][0]["latest_release"]["tag_name"], "v1.2.3");
    assert_eq!(payload["items"][0]["contributor_count"], 3);
}

#[test]
fn inspect_json_returns_metadata_and_readme() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["inspect", "example/rocket", "--readme", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["repository"]["full_name"], "example/rocket");
    assert_eq!(
        payload["repository"]["readme"],
        "# Rocket\n\nRust CLI README fixture.\n"
    );
    assert_eq!(
        payload["repository"]["latest_release"]["tag_name"],
        "v1.2.3"
    );
}

#[test]
fn tree_json_filters_by_glob_and_depth() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "tree",
            "example/rocket",
            "--path",
            "src/*",
            "--depth",
            "2",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["reference"], "main");
    assert_eq!(payload["items"].as_array().unwrap().len(), 1);
    assert_eq!(payload["items"][0]["path"], "src/lib.rs");
}

#[test]
fn code_json_searches_remote_file_content_with_context() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "code",
            "example/rocket",
            "gitquarry",
            "--path",
            "src/*.rs",
            "--context",
            "1",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["searched_files"], 1);
    assert_eq!(payload["items"][0]["path"], "src/lib.rs");
    assert_eq!(payload["items"][0]["line"], 2);
    assert_eq!(payload["items"][0]["lines"].as_array().unwrap().len(), 3);
}

#[test]
fn mcp_lists_gitquarry_tools() {
    let temp = TempDir::new().unwrap();
    let mut command = local_command(&temp);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "server/discover",
                "params": {"_meta": mcp_meta()}
            })
        )
        .unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list",
                "params": {"_meta": mcp_meta()}
            })
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let responses = stdout
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(responses[0]["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(responses[0]["result"]["resultType"], "complete");
    assert_eq!(
        responses[0]["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "gitquarry"
    );
    assert_eq!(responses[1]["result"]["resultType"], "complete");
    assert_eq!(responses[1]["result"]["cacheScope"], "public");
    assert_eq!(responses[1]["result"]["ttlMs"], 300_000);
    let tools = responses[1]["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|tool| tool["name"] == "gitquarry_search"));
    assert!(tools.iter().any(|tool| tool["name"] == "gitquarry_skill"));
}

/// Sends newline-delimited requests to `gitquarry mcp` and returns its responses in order.
fn mcp_exchange(mut command: Command, requests: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut child = command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for request in requests {
        writeln!(stdin, "{request}").unwrap();
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn mcp_initialize(version: &str) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": version,
            "capabilities": {},
            "clientInfo": {"name": "legacy-client", "version": "1.0.0"}
        }
    })
}

#[test]
fn mcp_serves_legacy_clients_after_initialize() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, request_count) = start_fixture_server();
    let responses = mcp_exchange(
        base_command(&temp, &host),
        &[
            mcp_initialize("2025-06-18"),
            serde_json::json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
            serde_json::json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
            // Legacy clients may send `_meta` for other reasons, such as progress tokens.
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "tools/call",
                "params": {
                    "_meta": {"progressToken": 7},
                    "name": "gitquarry_search",
                    "arguments": {"query": "rust cli", "limit": 1}
                }
            }),
        ],
    );
    stop_tx.send(()).ok();

    // The notification gets no response.
    assert_eq!(responses.len(), 4);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(responses[0]["result"]["serverInfo"]["name"], "gitquarry");
    assert_eq!(responses[1]["result"], serde_json::json!({}));
    assert!(
        !responses[2]["result"]["tools"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(responses[3]["result"]["isError"], false);
    assert_eq!(request_count.load(Ordering::SeqCst), 1);
}

#[test]
fn mcp_offers_newest_legacy_version_for_unknown_initialize_version() {
    let temp = TempDir::new().unwrap();
    let responses = mcp_exchange(local_command(&temp), &[mcp_initialize("1999-01-01")]);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-11-25");
}

#[test]
fn mcp_checks_versions_named_after_initialize() {
    let temp = TempDir::new().unwrap();
    let mut unsupported = mcp_meta();
    unsupported["io.modelcontextprotocol/protocolVersion"] = "2025-11-25".into();
    let list = |id: u64, meta: serde_json::Value| {
        serde_json::json!({
            "jsonrpc": "2.0", "id": id, "method": "tools/list", "params": {"_meta": meta}
        })
    };
    let responses = mcp_exchange(
        local_command(&temp),
        &[
            mcp_initialize("2025-11-25"),
            list(2, mcp_meta()),
            list(3, unsupported),
        ],
    );
    assert_eq!(responses[1]["result"]["resultType"], "complete");
    assert_eq!(responses[2]["error"]["code"], -32022);
}

#[test]
fn mcp_rejects_missing_request_metadata() {
    let temp = TempDir::new().unwrap();
    let mut command = local_command(&temp);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let response: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(response["error"]["code"], -32602);
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("clientCapabilities")
    );
}

#[test]
fn mcp_rejects_unsupported_protocol_version() {
    let temp = TempDir::new().unwrap();
    let mut command = local_command(&temp);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        let mut meta = mcp_meta();
        meta["io.modelcontextprotocol/protocolVersion"] =
            serde_json::Value::String("2025-11-25".to_string());
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "server/discover",
                "params": {"_meta": meta}
            })
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let response: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(response["error"]["code"], -32022);
    assert_eq!(response["error"]["data"]["requested"], "2025-11-25");
    assert_eq!(response["error"]["data"]["supported"][0], "2026-07-28");
}

#[test]
fn mcp_search_tool_calls_gitquarry_search() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, request_count) = start_fixture_server();
    let mut command = base_command(&temp, &host);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "_meta": mcp_meta(),
                    "name": "gitquarry_search",
                    "arguments": {
                        "query": "rust cli",
                        "limit": 1
                    }
                }
            })
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(request_count.load(Ordering::SeqCst), 1);
    let response: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(response["result"]["resultType"], "complete");
    assert_eq!(response["result"]["isError"], false);
    assert_eq!(
        response["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "gitquarry"
    );
    let text = response["result"]["content"][0]["text"].as_str().unwrap();
    let payload: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(payload["items"][0]["full_name"], "example/rocket");
}

#[test]
fn mcp_unknown_tool_is_a_protocol_error() {
    let temp = TempDir::new().unwrap();
    let mut command = local_command(&temp);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "_meta": mcp_meta(),
                    "name": "missing_tool",
                    "arguments": {}
                }
            })
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let response: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(response["error"]["code"], -32602);
}

#[test]
fn mcp_rejects_invalid_tool_arguments() {
    let temp = TempDir::new().unwrap();
    let mut command = local_command(&temp);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for (id, arguments) in [
            (1, serde_json::json!({"query": "rust cli", "limit": "one"})),
            (
                2,
                serde_json::json!({"query": "rust cli", "unexpected": true}),
            ),
            (3, serde_json::json!({"query": "rust cli", "limit": -1})),
        ] {
            writeln!(
                stdin,
                "{}",
                serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "method": "tools/call",
                    "params": {
                        "_meta": mcp_meta(),
                        "name": "gitquarry_search",
                        "arguments": arguments
                    }
                })
            )
            .unwrap();
        }
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let responses = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[0]["error"]["code"], -32602);
    assert!(
        responses[0]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("limit")
    );
    assert_eq!(responses[1]["error"]["code"], -32602);
    assert!(
        responses[1]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("unexpected")
    );
    assert_eq!(responses[2]["error"]["code"], -32602);
    assert!(
        responses[2]["error"]["message"]
            .as_str()
            .unwrap()
            .contains("limit")
    );
}

#[test]
fn mcp_tool_failure_is_returned_as_a_tool_result_error() {
    let temp = TempDir::new().unwrap();
    let host = "http://127.0.0.1:1/api/v3";
    let mut command = base_command(&temp, host);
    command
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            "{}",
            serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": {
                    "_meta": mcp_meta(),
                    "name": "gitquarry_search",
                    "arguments": {"query": "rust cli"}
                }
            })
        )
        .unwrap();
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    let response: serde_json::Value =
        serde_json::from_str(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    assert_eq!(response["result"]["resultType"], "complete");
    assert_eq!(response["result"]["isError"], true);
    assert!(
        response["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("failed")
    );
}

#[test]
fn search_plan_prints_compiled_query_without_auth_or_network() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, request_count) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args([
            "search",
            "release automation",
            "--language",
            "rust",
            "--topic",
            "cli",
            "--sort",
            "stars",
            "--plan",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(request_count.load(Ordering::SeqCst), 0);
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["plan"]["mode"], "native");
    assert_eq!(payload["plan"]["rank"], "native");
    assert_eq!(payload["plan"]["sort"], "stars");
    assert_eq!(payload["network"]["will_call_github"], false);
    assert_eq!(
        payload["plan"]["compiled_query"],
        "release automation language:rust topic:cli"
    );
}

#[test]
fn search_probe_attaches_path_and_code_evidence() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust cli",
            "--probe-path",
            "src/*.rs",
            "--probe-code",
            "gitquarry",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let probe = &payload["items"][0]["probe"];
    assert_eq!(probe["reference"], "main");
    assert_eq!(probe["matched_paths"][0]["path"], "src/lib.rs");
    assert_eq!(probe["searched_files"], 1);
    assert_eq!(probe["total_code_matches"], 1);
    assert_eq!(probe["code_matches"][0]["path"], "src/lib.rs");
}

#[test]
fn compare_json_returns_side_by_side_repository_metadata() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "compare",
            "example/rocket",
            "--tree-summary",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["total_count"], 1);
    assert_eq!(
        payload["items"][0]["repository"]["full_name"],
        "example/rocket"
    );
    assert_eq!(
        payload["items"][0]["repository"]["latest_release"]["tag_name"],
        "v1.2.3"
    );
    assert_eq!(payload["items"][0]["repository"]["contributor_count"], 3);
    assert_eq!(payload["items"][0]["tree_summary"]["blobs"], 3);
    assert_eq!(payload["items"][0]["tree_summary"]["trees"], 2);
}

#[test]
fn recipe_run_executes_toml_search_recipe() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();
    let recipe = temp.path().join("rust-cli.toml");
    fs::write(
        &recipe,
        r#"
query = "rust cli"
language = ["rust"]
format = "json"
progress = "off"
"#,
    )
    .unwrap();

    let output = base_command(&temp, &host)
        .args(["recipe", "run", &display_path(&recipe)])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["compiled_query"], "rust cli language:rust");
    assert_eq!(payload["items"][0]["full_name"], "example/rocket");
}

#[test]
fn source_path_delegates_to_opensrc_and_prints_path_only() {
    let temp = TempDir::new().unwrap();
    let fake = fake_opensrc(&temp, successful_opensrc_script());
    let fake_cwd = temp.path().join("project");
    let fake_path = temp.path().join("sources").join("vercel").join("next.js");
    let fake_cwd_display = display_path(&fake_cwd);
    let fake_path_display = display_path(&fake_path);
    let fake_spec = "vercel/next.js";

    let output = local_command(&temp)
        .env("GITQUARRY_OPENSRC_BIN", &fake)
        .env("GITQUARRY_FAKE_CWD", &fake_cwd_display)
        .env("GITQUARRY_FAKE_PATH", &fake_path_display)
        .env("GITQUARRY_FAKE_SPEC", fake_spec)
        .args([
            "source",
            "path",
            fake_spec,
            "--cwd",
            &fake_cwd_display,
            "--verbose",
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.trim(), fake_path_display);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("fetching fixture"));
}

#[test]
fn source_path_reports_missing_opensrc() {
    let temp = TempDir::new().unwrap();
    let missing = temp.path().join("missing-opensrc");

    let output = local_command(&temp)
        .env("GITQUARRY_OPENSRC_BIN", missing)
        .args(["source", "path", "vercel/next.js"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E_SOURCE_UNAVAILABLE"));
    assert!(stderr.contains("npm install -g opensrc"));
}

#[test]
fn source_path_reports_opensrc_failures() {
    let temp = TempDir::new().unwrap();
    let fake = fake_opensrc(&temp, failing_opensrc_script());

    let output = local_command(&temp)
        .env("GITQUARRY_OPENSRC_BIN", fake)
        .args(["source", "path", "missing/repo"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("fixture failure"));
    assert!(stderr.contains("E_SOURCE_FETCH"));
}

#[test]
fn auth_status_reports_saved_pat_only_when_env_override_active() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["auth", "status"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("no saved token"));
    assert!(stdout.contains("EnvGlobal"));
}

#[test]
fn auth_status_prefers_env_override_even_when_saved_token_exists() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();
    let credentials = format!("[hosts]\n\"{}\" = \"saved-token\"\n", host_key(&host));
    fs::write(temp.path().join("credentials.toml"), credentials).unwrap();

    let output = base_command(&temp, &host)
        .env("GITQUARRY_ALLOW_INSECURE_STORAGE", "1")
        .args(["auth", "status"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("environment override active"));
    assert!(stdout.contains("EnvGlobal"));
    assert!(stdout.contains("saved token also present"));
    assert!(stdout.contains("InsecureFile"));
}

#[test]
fn auth_login_persists_credentials_across_invocations() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let mut login = bare_command(&temp, &host);
    login
        .env("GITQUARRY_ALLOW_INSECURE_STORAGE", "1")
        .args(["auth", "login", "--token-stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = login.spawn().unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"fixture-token")
        .unwrap();
    let login_output = child.wait_with_output().unwrap();

    assert!(
        login_output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&login_output.stderr)
    );

    let search = bare_command(&temp, &host)
        .env("GITQUARRY_ALLOW_INSECURE_STORAGE", "1")
        .args(["search", "rust cli", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        search.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&search.stderr)
    );
}

#[test]
fn auth_logout_removes_insecure_credentials_without_opt_in_env() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();
    let credentials = format!("[hosts]\n\"{}\" = \"saved-token\"\n", host_key(&host));
    fs::write(temp.path().join("credentials.toml"), credentials).unwrap();

    let output = bare_command(&temp, &host)
        .args(["auth", "logout"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("logged out"));
    let credentials = fs::read_to_string(temp.path().join("credentials.toml")).unwrap();
    assert!(!credentials.contains("saved-token"));
}

#[test]
fn native_search_uses_only_one_search_request() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, request_count) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["search", "rust cli", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(request_count.load(Ordering::SeqCst), 1);
}

#[test]
fn deep_discover_skips_star_buckets_for_spaced_raw_stars_qualifier() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, request_count) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust Stars : >10",
            "--mode",
            "discover",
            "--depth",
            "deep",
            "--rank",
            "native",
            "--limit",
            "1",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(request_count.load(Ordering::SeqCst), 8);
}

#[test]
fn rank_requires_discover_mode() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["search", "rust cli", "--rank", "blended"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E_FLAG_REQUIRES_MODE"));
}

#[test]
fn weight_must_be_in_range() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust cli",
            "--mode",
            "discover",
            "--rank",
            "blended",
            "--weight-query",
            "4.2",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E_FLAG_CONFLICT"));
}

#[test]
fn invalid_search_flags_fail_before_auth_resolution() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["search", "rust cli", "--rank", "blended"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E_FLAG_REQUIRES_MODE"));
}

#[test]
fn invalid_inspect_target_fails_before_auth_resolution() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["inspect", "bad/repo/shape"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("repository must be in owner/repo form"));
}

#[test]
fn clap_parse_errors_are_wrapped_in_symbolic_error_codes() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["search", "rust cli", "--mode", "bogus"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E_FLAG_PARSE"));
}

#[test]
fn config_path_uses_the_agent_config_dir() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["config", "path"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.trim(),
        temp.path().join("config.toml").display().to_string()
    );
}

#[test]
fn config_show_returns_json_payload() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["config", "show"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        payload["config_path"],
        temp.path().join("config.toml").display().to_string()
    );
}

#[test]
fn version_subcommand_prints_the_package_version() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["version"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.trim(),
        format!("gitquarry {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_points_agents_to_embedded_skill() {
    let temp = TempDir::new().unwrap();

    let output = local_command(&temp).arg("--help").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Agent usage:"));
    assert!(stdout.contains("gitquarry skills get gitquarry"));
    assert!(stdout.contains("skills [list]"));
}

#[test]
fn agent_command_prints_embedded_skill_without_auth() {
    let temp = TempDir::new().unwrap();

    let output = local_command(&temp).arg("agent").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("# Gitquarry Operator"));
    assert!(stdout.contains("gitquarry search"));
}

#[test]
fn skills_commands_are_auth_free() {
    let temp = TempDir::new().unwrap();

    let list = local_command(&temp)
        .args(["skills", "list"])
        .output()
        .unwrap();
    assert!(list.status.success());
    let stdout = String::from_utf8(list.stdout).unwrap();
    assert!(stdout.contains("gitquarry"));
    assert!(stdout.contains("Core CLI usage guide"));

    let get = local_command(&temp)
        .args(["skills", "get", "gitquarry"])
        .output()
        .unwrap();
    assert!(get.status.success());
    let stdout = String::from_utf8(get.stdout).unwrap();
    assert!(stdout.contains("# Gitquarry Operator"));
    assert!(stdout.contains("## Workflow"));

    let path = local_command(&temp)
        .args(["skills", "path", "gitquarry"])
        .output()
        .unwrap();
    assert!(path.status.success());
    let stdout = String::from_utf8(path.stdout).unwrap();
    assert_eq!(stdout.trim(), "embedded://skills/gitquarry");
}

#[test]
fn completion_generation_matches_the_documented_shells() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = bare_command(&temp, &host)
        .args(["--generate-completion", "bash"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("_gitquarry()"));
}

#[test]
fn compact_output_is_minified_json() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["search", "rust cli", "--format", "compact"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("\n  "));
    let payload: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(payload["items"][0]["full_name"], "example/rocket");
}

#[test]
fn toon_output_contains_tabular_repository_rows() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["search", "rust cli", "--format", "toon"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("items"));
    assert!(stdout.contains("example/rocket"));
}

#[test]
fn csv_output_contains_header_and_repository_row() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["inspect", "example/rocket", "--format", "csv"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("full_name,html_url,description,stars"));
    assert!(stdout.contains("example/rocket"));
}

#[test]
fn inspect_uses_last_contributor_page_not_per_page_parameter() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["inspect", "example/big", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["repository"]["contributor_count"], 37);
}

#[test]
fn inspect_tolerates_large_repository_contributor_api_failures() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["inspect", "example/huge", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(payload["repository"]["contributor_count"].is_null());
}

#[test]
fn inspect_handles_empty_repository_contributor_response() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args(["inspect", "example/empty", "--format", "json"])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["repository"]["contributor_count"], 0);
}

#[test]
fn discover_search_handles_empty_repository_contributor_response() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "empty repo",
            "--mode",
            "discover",
            "--format",
            "json",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["items"][0]["full_name"], "example/empty");
    assert_eq!(payload["items"][0]["contributor_count"], 0);
}

#[test]
fn progress_on_writes_to_stderr_only() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust cli",
            "--mode",
            "discover",
            "--format",
            "json",
            "--progress",
            "on",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    serde_json::from_str::<serde_json::Value>(stdout.trim()).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("[gitquarry]"));
}

#[test]
fn progress_auto_stays_quiet_off_tty() {
    let temp = TempDir::new().unwrap();
    let (host, stop_tx, _) = start_fixture_server();

    let output = base_command(&temp, &host)
        .args([
            "search",
            "rust cli",
            "--mode",
            "discover",
            "--format",
            "json",
            "--progress",
            "auto",
        ])
        .output()
        .unwrap();

    stop_tx.send(()).ok();

    assert!(output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("[gitquarry]"));
}
