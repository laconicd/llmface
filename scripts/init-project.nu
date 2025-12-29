rustup target add wasm32-unknown-unknown

cargo install --locked trunk
cargo install wasm-pack
cargo install leptosfmt
cargo install cargo-edit

cargo add console_error_panic_hook
cargo add console_log
cargo add log
cargo add leptos --features csr
cargo add leptos_router
cargo add serde
cargo add serde_json
cargo add web_sys --features console,Window,Request,RequestInit,Response,Headers,Storage
cargo add wasm-bindgen
cargo add wasm-bindgen-futures

cargo add --dev wasm-bindgen-test
