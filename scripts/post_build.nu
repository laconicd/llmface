#!/usr/bin/env nu

# generate main.js
let dist: string = "dist/.stage"
let js: string = ls $dist | where name =~ 'llmface-.*\.js$' | get name | first | path basename
let wasm: string = ls $dist | where name =~ 'llmface-.*\.wasm$' | get name | first | path basename

let entry = $"
import init, * as bindings from '/($js)';
const wasm = await init\({ module_or_path: '/($wasm)' }\);
window.wasmBindings = bindings;
dispatchEvent\(new CustomEvent\('TrunkApplicationStarted', {detail: {wasm}}\)\);
"

$entry | save -f $"($dist)/main.js"
