# Recupere le loader Vulkan officiel (vulkan-1.dll, LunarG/Khronos, licences MIT et Apache 2.0, redistribuable) dans
# release-assets\vulkan. VoiceClone.exe et zonos3-server.exe l'importent directement : sans lui, un PC sans pilote
# graphique recent n'ouvre meme pas le programme (« vulkan-1.dll introuvable ») au lieu de se rabattre sur le processeur.
# La signature Authenticode de LunarG est verifiee ; l'archive n'est jamais executee.
#   .\scripts\fetch-vulkan-loader.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$out = "$root\release-assets\vulkan"
if ((Test-Path "$out\vulkan-1.dll") -and (Test-Path "$out\VulkanRT-License.txt")) { "deja present : $out"; return }
$tmp = Join-Path $env:TEMP "vkrt-$PID"
New-Item -ItemType Directory $tmp | Out-Null
try {
    curl.exe -sSL --fail -o "$tmp\rt.zip" 'https://sdk.lunarg.com/sdk/download/latest/windows/vulkan-runtime-components.zip'
    if ($LASTEXITCODE) { throw 'telechargement du runtime Vulkan impossible' }
    Expand-Archive "$tmp\rt.zip" "$tmp\x" -Force
    $dll = Get-ChildItem "$tmp\x" -Recurse -Filter vulkan-1.dll | Where-Object { $_.FullName -match '\\x64\\' } | Select-Object -First 1
    $lic = Get-ChildItem "$tmp\x" -Recurse -Filter VulkanRT-License.txt | Select-Object -First 1
    if (-not $dll -or -not $lic) { throw 'vulkan-1.dll (x64) ou la licence manque dans l archive' }
    $sig = Get-AuthenticodeSignature $dll.FullName
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch 'CN="?LunarG, Inc\.') { throw "signature invalide ou inattendue : $($sig.Status) $($sig.SignerCertificate.Subject)" }
    New-Item -ItemType Directory $out -Force | Out-Null
    Copy-Item $dll.FullName "$out\vulkan-1.dll"
    Copy-Item $lic.FullName "$out\VulkanRT-License.txt"
    "vulkan-1.dll $($dll.VersionInfo.FileVersion) (signe LunarG) -> $out  SHA-256 $((Get-FileHash "$out\vulkan-1.dll").Hash)"
} finally { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
