# Windows PowerShell 5.1 veya PowerShell 7. Depo disindan da cagrilabilir.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'target\surum'
$data = Join-Path $out 'veri'
$frames = @('filiz.bin','fitil.bin','kartlar.bin','manta.bin','pati.bin','pervane.bin','pof.bin','sahne.bin','tuplu.bin')
$zip = 'Pervaz-Windows.zip'
$setup = 'Pervaz-Kur.exe'
$work = Join-Path $out ('.paket-' + [guid]::NewGuid().ToString('N'))
$timer = [Diagnostics.Stopwatch]::StartNew()

foreach ($entry in Get-ChildItem -LiteralPath $data -Force) {
    if ($entry.Name -cnotin $frames -or $entry.PSIsContainer -or
        ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Beklenmeyen dosya: $($entry.Name)"
    }
}
$total = 0
foreach ($name in $frames) {
    if (!(Test-Path -LiteralPath (Join-Path $data $name) -PathType Leaf)) {
        throw "Eksik dosya: $name"
    }
    if ($name -notin 'kartlar.bin','sahne.bin') {
        $f = [IO.File]::OpenRead((Join-Path $data $name))
        try {
            $magic = New-Object byte[] 4
            if ($f.Read($magic,0,4) -ne 4 -or [Text.Encoding]::ASCII.GetString($magic) -cne 'FTL3') {
                throw "FTL3 bekleniyor: $name"
            }
            $total += $f.Length
        } finally { $f.Dispose() }
    }
}
if ($total -gt 370000000) { throw "Maskotlar 370 MB sinirini asti: $total" }
New-Item -ItemType Directory -Path $work | Out-Null
Push-Location -LiteralPath $root
try {
    cargo build --locked --release --target-dir target
    if ($LASTEXITCODE -ne 0) { throw 'Pervaz derlenemedi.' }
    cargo build --locked --release --manifest-path kurulum/Cargo.toml --target-dir kurulum/target
    if ($LASTEXITCODE -ne 0) { throw 'Kurulum derlenemedi.' }
    $app = Join-Path $root 'target\release\pervaz.exe'
    # Paketteki lisans dosyasinda baskalarindan gelen parcalar da yazar.
    $license = Join-Path $work 'LICENSE'
    [IO.File]::WriteAllText($license, [IO.File]::ReadAllText((Join-Path $root 'LICENSE')).TrimEnd() + "`n" + [IO.File]::ReadAllText((Join-Path $root 'paket\UCUNCU.txt')))
    # Program gercekten acilabiliyor mu: eksik kitaplik islevi ancak acilista belli olur.
    Add-Type 'using System.Runtime.InteropServices;public static class HataKipi{[DllImport("kernel32.dll")]public static extern uint SetErrorMode(uint m);}'
    $kip = [HataKipi]::SetErrorMode(1)
    $bilgi = New-Object Diagnostics.ProcessStartInfo $app, '--sina'
    $bilgi.UseShellExecute = $false
    $dene = [Diagnostics.Process]::Start($bilgi)
    [HataKipi]::SetErrorMode($kip) | Out-Null
    if (!$dene.WaitForExit(15000)) { $dene.Kill(); throw 'Pervaz acilamiyor.' }
    if ($dene.ExitCode -ne 0) { throw ('Pervaz acilamiyor: 0x{0:x8}' -f $dene.ExitCode) }
    # Kurulum penceresi boyu yazar, yazdigi dogru olsun.
    $resim = Get-Content -Raw -LiteralPath (Join-Path $root 'kurulum\src\resim.rs')
    if ($resim -notmatch 'const MB: u32 = (\d+);') { throw 'Boy bulunamadi.' }
    $yazan = [int]$Matches[1]
    $mb = ($frames | ForEach-Object { (Get-Item -LiteralPath (Join-Path $data $_)).Length } | Measure-Object -Sum).Sum
    $mb = ($mb + (Get-Item -LiteralPath $app).Length) / 1000000
    if ([Math]::Abs($mb - $yazan) -gt 6) { throw "Kurulum $yazan MB yaziyor, gercek $([int]$mb) MB" }
    $builder = Join-Path $root 'kurulum\target\release'
    # Yalniz paket yazici calisir. Iki exe de veri olarak okunur.
    & (Join-Path $builder 'paketle.exe') (Join-Path $builder 'kurulum.exe') $app $data $license (Join-Path $work $setup)
    if ($LASTEXITCODE -ne 0) { throw 'Paket yazilamadi.' }

    $archive = [IO.Compression.ZipFile]::Open((Join-Path $work $zip), 'Create')
    try {
        foreach ($name in ($frames + @('LICENSE','pervaz.exe'))) {
            $src = switch ($name) {
                'pervaz.exe' { $app }
                'LICENSE' { $license }
                default { Join-Path $data $name }
            }
            $level = if ($name -in $frames) { 'NoCompression' } else { 'Optimal' }
            [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive,$src,$name,$level) | Out-Null
        }
    } finally { $archive.Dispose() }

    $lines = foreach ($name in $setup,$zip) {
        $p = Join-Path $work $name
        $len = (Get-Item -LiteralPath $p).Length
        if ($len -ge 400000000) { throw "400 MB siniri asildi: $name" }
        Write-Host "$name $len bayt"
        $hash = (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
    [IO.File]::WriteAllText((Join-Path $work 'Windows.sha256'), (($lines -join "`n") + "`n"))
    # Yarida kalirsa eski ozet yeni paketin yaninda durmasin.
    $ozet = Join-Path $out 'Windows.sha256'
    if (Test-Path -LiteralPath $ozet) { Remove-Item -LiteralPath $ozet }
    foreach ($name in $setup,$zip,'Windows.sha256') {
        Move-Item -LiteralPath (Join-Path $work $name) -Destination (Join-Path $out $name) -Force
    }
    $lines
    Write-Host ('Toplam {0:N2} sn' -f $timer.Elapsed.TotalSeconds)
} finally {
    Pop-Location
    # Gecici dizinden yalniz bu betigin olusturdugu dosyalari temizle.
    foreach ($name in $setup,$zip,'Windows.sha256','LICENSE') {
        $p = Join-Path $work $name
        if (Test-Path -LiteralPath $p -PathType Leaf) { Remove-Item -LiteralPath $p -ErrorAction Continue }
    }
    [IO.Directory]::Delete($work)
}
