# Export every page of encryption_flow.drawio to docs/assets/flow_NN_<name>.webp,
# and the diagram of the user guide (guide_who_sends_what.drawio) to guide/images/manual/.
# Usage (from anywhere): pwsh -File docs/assets/export_diagrams.ps1
# The .drawio file is the source of truth: edit it in draw.io, then run this script.
# Page numbers start at 1 (draw.io 27.0.2 and later; older versions start at 0).
# Pages (order in the draw.io tab bar):
#   1 who does what, when   2 key chain   3 anatomy of the vault   4 invitation   5 save and two vaults
#   6 which code runs what   7 from source to one file   8 life of a vault
#   9 update a vault

$ErrorActionPreference = "Stop"
$drawio = "$env:LOCALAPPDATA\Programs\draw.io\draw.io.exe"
$src = Join-Path $PSScriptRoot "encryption_flow.drawio"
$tmp = Join-Path $env:TEMP "kinlight_diagrams"
New-Item -ItemType Directory -Force $tmp | Out-Null

# Page number, then file name. A plain array: an ordered hashtable with integer keys is indexed by position.
$pages = @(
    @(1, "flow_01_who_does_what"),
    @(2, "flow_02_key_chain"),
    @(3, "flow_03_vault_anatomy"),
    @(4, "flow_04_invitation"),
    @(5, "flow_05_save_two_vaults"),
    @(6, "flow_06_who_runs_what"),
    @(7, "flow_07_source_to_file"),
    @(8, "flow_08_life_of_a_vault"),
    @(9, "flow_09_update_vault")
)

foreach ($page in $pages) {
    $n, $name = $page
    $png = Join-Path $tmp ($name + ".png")
    & $drawio -x -f png -s 2 -b 20 --theme light -p $n -o $png $src 2>$null | Out-Null
    Write-Host "$name <- page $n"
}

# The diagram of the home page of the user guide.
$png = Join-Path $tmp "who_sends_what.png"
& $drawio -x -f png -s 2 -b 20 --theme light -o $png (Join-Path $PSScriptRoot "guide_who_sends_what.drawio") 2>$null | Out-Null

uv run --no-project --with pillow python -c @"
import pathlib, sys
from PIL import Image
src, dst = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
for p in sorted(src.glob('*.png')):
    folder = dst if p.stem.startswith('flow_') else dst.parents[1] / 'guide' / 'images' / 'manual'
    out = folder / (p.stem + '.webp')
    Image.open(p).save(out, 'WEBP', quality=90, method=6)
    print(out.name, out.stat().st_size // 1024, 'KB')
"@ $tmp $PSScriptRoot

Remove-Item -Recurse -Force $tmp
