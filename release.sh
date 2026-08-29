rm *wasm

# builds WASM target and serves

cargo build --target wasm32-unknown-unknown --release
mv target/wasm32-unknown-unknown/release/Train_on_Time.wasm .
python3 -m http.server 8000
