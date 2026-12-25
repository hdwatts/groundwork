//! Stands in for a language server. Linked or copied under a server's name, it acts as that
//! server: see `groundwork_core::lsp::fake`.

fn main() {
    let name = std::env::args()
        .next()
        .and_then(|a| a.rsplit('/').next().map(str::to_string))
        .unwrap_or_else(|| "fake-lsp".into());
    groundwork_core::lsp::fake::serve(&name, std::io::stdin().lock(), std::io::stdout().lock());
}
