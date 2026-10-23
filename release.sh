rm *wasm

# build WASM target
cargo build --target wasm32-unknown-unknown --release
mv target/wasm32-unknown-unknown/release/Train_on_Time.wasm .

# copy relevant files to /dist
rm -r dist
mkdir dist
cp index.html dist
cp Train_on_Time.wasm dist
cp assets/favicon.ico dist
cp mqwasm.js dist
cp assets/nandaka_western.ttf dist
cp assets/kinako_mochi.ttf dist

# serve files (localhost:8000)
cd dist && python3 -m http.server 8000
