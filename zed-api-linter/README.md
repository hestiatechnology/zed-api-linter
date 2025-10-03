# Google API Linter Zed Extension

This Zed extension integrates the Google API Linter to provide real-time linting for Protobuf files.

## Features

*   Lints `.proto` files using `api-linter` on save.
*   Displays linting errors and warnings as diagnostics in the Zed editor.

## Prerequisites

Before installing and using this extension, you need to have the following installed:

*   **Rust and Cargo:** Follow the instructions on [rust-lang.org](https://www.rust-lang.org/tools/install).
*   **Go:** Required for installing `api-linter`. Follow the instructions on [go.dev/doc/install](https://go.dev/doc/install).
*   **Google API Linter (`api-linter`):** Install it using the Go command:
    ```bash
    go install github.com/googleapis/api-linter/cmd/api-linter@latest
    ```
    Ensure that `$HOME/go/bin` is included in your system's `PATH` environment variable.

## Installation

1.  **Clone the repositories:**
    First, clone both the `api-linter-server` and `zed-api-linter` projects to your local machine.

2.  **Build the Language Server:**
    Navigate to the `api-linter-server` directory and build the executable:
    ```bash
    cd /path/to/api-linter-server
    cargo build
    ```
    This will create the language server executable at `/path/to/api-linter-server/target/debug/api-linter-server`.

3.  **Build the Zed Extension:**
    Navigate to the `zed-api-linter` directory and build the WebAssembly module:
    ```bash
    cd /path/to/zed-api-linter
    rustup target add wasm32-unknown-unknown # If not already installed
    cargo build --target wasm32-unknown-unknown
    ```
    This will generate the `.wasm` file in `target/wasm32-unknown-unknown/debug/zed_api_linter.wasm`.

4.  **Install in Zed:**
    *   Open the Zed editor.
    *   Go to `Zed` -> `Extensions` (or press `Ctrl+,` and search for "Extensions").
    *   Click on the "Install a dev extension..." button.
    *   Navigate to and select the root directory of the `zed-api-linter` project (e.g., `/path/to/zed-api-linter`).

## Usage

1.  Open any `.proto` file in Zed.
2.  Save the file (`Ctrl+S` or `Cmd+S`).
3.  The Google API Linter will run in the background, and any detected issues will appear as diagnostics in Zed's problems panel and inline in the editor.

## Development

To develop this extension, you will primarily work with:

*   `zed-api-linter/extension.toml`: Extension metadata and language server configuration.
*   `zed-api-linter/src/lib.rs`: The main extension logic, which launches the language server.
*   `api-linter-server/Cargo.toml`: Dependencies for the language server.
*   `api-linter-server/src/main.rs`: The language server implementation, handling LSP communication and running `api-linter`.

## Troubleshooting

*   **Linter not running:** Ensure `api-linter` is installed and accessible in your system's `PATH`.
*   **Diagnostics not appearing:** Check Zed's extension logs for any errors from the `Google API Linter` extension or the `api-linter-server`.
*   **`cargo build` errors:** Ensure you have the `wasm32-unknown-unknown` target installed (`rustup target add wasm32-unknown-unknown`).
