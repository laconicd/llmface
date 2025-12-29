#!/usr/bin/env nu

# curl -sLO https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.11.1/highlight.min.js --output-dir assets/

let base_url = "https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.11.1";
let files_to_download = ["highlight.min.js"];

$files_to_download | each { |f|
    let download_url = $"($base_url)/($f)";
    let save_path = $"assets/($f)";

    http get $download_url | save -f $save_path
    print $"✅ Downloaded ($f) to ($save_path)"
}
