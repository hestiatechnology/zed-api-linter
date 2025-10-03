use lsp_server::{Connection, Message, Notification, Request, RequestId, Response};
use lsp_types::{
    notification::{DidSaveTextDocument, Notification as _},
    request::{Initialize, Request as _},
    Diagnostic, DiagnosticSeverity, DidSaveTextDocumentParams, InitializeParams, Position, Range,
    ServerCapabilities, TextDocumentSyncCapability, TextDocumentSyncKind,
};
use serde::{Deserialize, Serialize};
use std::error::Error;

// Data structures for parsing api-linter output
#[derive(Debug, Serialize, Deserialize)]
struct LinterOutput {
    file_path: String,
    problems: Vec<Problem>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Problem {
    message: String,
    location: Location,
    rule_id: String,
    rule_doc_uri: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Location {
    start_position: LinterPosition,
    end_position: LinterPosition,
}

#[derive(Debug, Serialize, Deserialize)]
struct LinterPosition {
    line_number: u32,
    column_number: u32,
}

fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    // Create the transport
    let (connection, io_threads) = Connection::stdio();

    // Run the server and wait for the two threads to end (typically by trigger LSP Exit event).
    let server_capabilities = serde_json::to_value(&ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Kind(
            TextDocumentSyncKind::SAVE,
        )),
        ..Default::default()
    })
    .unwrap();
    let initialization_params = connection.initialize(server_capabilities)?;

    main_loop(&connection, initialization_params)?;
    io_threads.join()?;

    Ok(())
}

fn main_loop(
    connection: &Connection,
    params: serde_json::Value,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    let _params: InitializeParams = serde_json::from_value(params).unwrap();
    for msg in &connection.receiver {
        match msg {
            Message::Request(req) => {
                if connection.handle_shutdown(&req)? {
                    return Ok(());
                }
                // Handle other requests if necessary
            }
            Message::Response(_resp) => {}
            Message::Notification(not) => {
                if not.method == DidSaveTextDocument::METHOD {
                    let params: DidSaveTextDocumentParams = serde_json::from_value(not.params)?;
                    let uri = params.text_document.uri;
                    if let Ok(path) = uri.to_file_path() {
                        let diagnostics = run_linter(&path)?;
                        let not = Notification::new(
                            "textDocument/publishDiagnostics".to_string(),
                            lsp_types::PublishDiagnosticsParams {
                                uri,
                                diagnostics,
                                version: None,
                            },
                        );
                        connection.sender.send(Message::Notification(not))?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn run_linter(path: &std::path::Path) -> Result<Vec<Diagnostic>, Box<dyn Error + Sync + Send>> {
    let output = std::process::Command::new("api-linter")
        .arg("--output-format=json")
        .arg(path)
        .output()?;

    if !output.stdout.is_empty() {
        let lint_results: Vec<LinterOutput> = serde_json::from_slice(&output.stdout)?;
        let diagnostics = lint_results
            .into_iter()
            .flat_map(|result| {
                result.problems.into_iter().map(|problem| {
                    let start_pos = Position {
                        line: problem.location.start_position.line_number.saturating_sub(1),
                        character: problem.location.start_position.column_number.saturating_sub(1),
                    };
                    let end_pos = Position {
                        line: problem.location.end_position.line_number.saturating_sub(1),
                        character: problem.location.end_position.column_number.saturating_sub(1),
                    };
                    Diagnostic {
                        range: Range::new(start_pos, end_pos),
                        severity: Some(DiagnosticSeverity::WARNING),
                        code: Some(lsp_types::NumberOrString::String(problem.rule_id)),
                        source: Some("api-linter".to_string()),
                        message: problem.message,
                        ..Default::default()
                    }
                })
            })
            .collect();
        return Ok(diagnostics);
    }

    Ok(vec![])
}
''
