<#
.SYNOPSIS
    Installe les prérequis manquants sous Windows, compile Escarmouche et génère maj.json / maj.cfg.
.EXAMPLE
    .\tools\build.ps1
    .\tools\build.ps1 -MajUrl "https://votre-serveur/escarmouche/"
    .\tools\build.ps1 -SkipPrereqs -NoTest
#>
[CmdletBinding()]
param(
    [string]$MajUrl = $env:MAJ_URL,
    [switch]$SkipPrereqs,
    [switch]$NoTest
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$GodotVersion = "4.5.1-stable"
$GodotTplDir  = Join-Path $env:APPDATA "Godot\export_templates\$($GodotVersion -replace '-', '.')"
$GodotBinDir  = Join-Path $env:LOCALAPPDATA "GodotBin"
$Root         = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

function Step([string]$Msg) {
    Write-Host "`n==> $Msg" -ForegroundColor Cyan
}

function Refresh-Path {
    $machine = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $user    = [Environment]::GetEnvironmentVariable("Path", "User")
    $extra   = @((Join-Path $env:USERPROFILE ".cargo\bin"), $GodotBinDir) | Where-Object { Test-Path $_ }
    $parts   = (@($machine, $user) + $extra) -join ";" -split ";" | Where-Object { $_ } | Select-Object -Unique
    $env:Path = $parts -join ";"
}

function Add-UserPath([string]$Dir) {
    $cur = [Environment]::GetEnvironmentVariable("Path", "User")
    $list = @($cur -split ";" | Where-Object { $_ })
    if ($list -notcontains $Dir) {
        [Environment]::SetEnvironmentVariable("Path", (($list + $Dir) -join ";"), "User")
    }
    Refresh-Path
}

function Ensure-Winget {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw "winget est introuvable. Installez 'App Installer' depuis le Microsoft Store ou installez les prérequis manuellement."
    }
}

function Install-Winget([string]$Id, [string]$ExtraArgs = "") {
    Ensure-Winget
    $args = @("install", "--id", $Id, "-e", "--accept-package-agreements", "--accept-source-agreements")
    if ($ExtraArgs) { $args += @("--override", $ExtraArgs) }
    & winget @args
    if ($LASTEXITCODE -ne 0) { throw "Échec de l'installation winget pour $Id (code $LASTEXITCODE)." }
    Refresh-Path
}

function Download-File([string]$Url, [string]$Dest) {
    if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
        & curl.exe -fSL --retry 3 -o $Dest $Url
        if ($LASTEXITCODE -ne 0) { throw "Échec du téléchargement : $Url" }
    } else {
        Invoke-WebRequest -Uri $Url -OutFile $Dest -UseBasicParsing
    }
}

function Verify-Sha512([string]$FilePath, [string]$SumsFile) {
    $name = [IO.Path]::GetFileName($FilePath)
    $line = Get-Content $SumsFile | Where-Object { $_ -match "\s+\*?$([regex]::Escape($name))$" } | Select-Object -First 1
    if (-not $line) { throw "Empreinte SHA-512 introuvable pour $name." }
    $expected = ($line -split "\s+")[0].ToLowerInvariant()
    $actual   = (Get-FileHash -Algorithm SHA512 -Path $FilePath).Hash.ToLowerInvariant()
    if ($actual -ne $expected) { throw "Empreinte SHA-512 invalide pour $name ($actual != $expected)." }
}

function Find-GodotConsole {
    $local = Join-Path $GodotBinDir "godot_console.exe"
    if (Test-Path $local) { return $local }
    foreach ($cmd in @("godot_console", "godot")) {
        $found = Get-Command $cmd -ErrorAction SilentlyContinue
        if ($found) {
            try {
                $ver = (& $found.Source --version 2>&1) | Out-String
                if ($ver -match "^$([regex]::Escape($GodotVersion -replace '-', '.'))") {
                    return $found.Source
                }
            } catch {}
        }
    }
    return $null
}

function Has-VcTools {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) { return $false }
    $inst = & $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
    return [bool]($inst | Where-Object { $_ })
}

Push-Location $Root
try {
    Refresh-Path

    if (-not $SkipPrereqs) {
        Step "Vérification des prérequis"

        # 1. Git
        if (Get-Command git -ErrorAction SilentlyContinue) {
            Write-Host "  [ok] Git : $(git --version)"
        } else {
            Write-Host "  [+] Installation de Git..."
            Install-Winget "Git.Git"
        }

        # 2. Visual Studio C++ Build Tools (link.exe pour Rust MSVC)
        if (Has-VcTools) {
            Write-Host "  [ok] Visual Studio C++ Build Tools"
        } else {
            Write-Host "  [+] Installation de Visual Studio 2022 Build Tools (C++)..."
            Install-Winget "Microsoft.VisualStudio.2022.BuildTools" "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        }

        # 3. Rust (rustup + version figée par rust-toolchain.toml)
        if (Get-Command rustup -ErrorAction SilentlyContinue) {
            Write-Host "  [ok] Rustup : $(rustup --version 2>&1 | Select-Object -First 1)"
        } else {
            Write-Host "  [+] Installation de Rustup..."
            Install-Winget "Rustlang.Rustup"
        }
        & rustup toolchain install
        if ($LASTEXITCODE -ne 0) { throw "Échec de rustup toolchain install." }

        # 4. Godot + modèles d'export
        $baseUrl  = "https://github.com/godotengine/godot/releases/download/$GodotVersion"
        $needBin  = -not (Find-GodotConsole)
        $needTpl  = -not (Test-Path (Join-Path $GodotTplDir "windows_release_x86_64.exe"))
        $tmpDir   = Join-Path $env:TEMP ("escarmouche_godot_" + [guid]::NewGuid().ToString("N"))

        if ($needBin -or $needTpl) {
            New-Item -ItemType Directory -Force -Path $tmpDir | Out-Null
            try {
                $sums = Join-Path $tmpDir "SHA512-SUMS.txt"
                Download-File "$baseUrl/SHA512-SUMS.txt" $sums

                if ($needBin) {
                    Write-Host "  [+] Téléchargement de Godot $GodotVersion..."
                    $zip = Join-Path $tmpDir "Godot_v${GodotVersion}_win64.exe.zip"
                    Download-File "$baseUrl/Godot_v${GodotVersion}_win64.exe.zip" $zip
                    Verify-Sha512 $zip $sums
                    New-Item -ItemType Directory -Force -Path $GodotBinDir | Out-Null
                    Expand-Archive -Force $zip -DestinationPath $GodotBinDir
                    Move-Item -Force (Join-Path $GodotBinDir "Godot_v${GodotVersion}_win64.exe") (Join-Path $GodotBinDir "godot.exe")
                    Move-Item -Force (Join-Path $GodotBinDir "Godot_v${GodotVersion}_win64_console.exe") (Join-Path $GodotBinDir "godot_console.exe")
                    Add-UserPath $GodotBinDir
                }

                if ($needTpl) {
                    Write-Host "  [+] Téléchargement des modèles d'export Godot $GodotVersion (~1 Go)..."
                    $tpz = Join-Path $tmpDir "Godot_v${GodotVersion}_export_templates.tpz"
                    Download-File "$baseUrl/Godot_v${GodotVersion}_export_templates.tpz" $tpz
                    Verify-Sha512 $tpz $sums
                    $zipTpl = Join-Path $tmpDir "templates.zip"
                    $extTpl = Join-Path $tmpDir "templates_out"
                    Move-Item -Force $tpz $zipTpl
                    Expand-Archive -Force $zipTpl -DestinationPath $extTpl
                    New-Item -ItemType Directory -Force -Path $GodotTplDir | Out-Null
                    Copy-Item -Force (Join-Path $extTpl "templates\*") $GodotTplDir
                }
            } finally {
                Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
            }
        } else {
            Write-Host "  [ok] Godot $GodotVersion et modèles d'export"
        }
    }

    $godot = Find-GodotConsole
    if (-not $godot) {
        throw "Godot $GodotVersion introuvable. Relancez sans -SkipPrereqs."
    }

    # 5. Compilation Rust de la bibliothèque GDExtension et de l'éditeur d'unités autonome
    Step "Compilation de bridge.dll et EscarmoucheUnitEditor.exe (release)"
    & cargo build --release -p bridge -p unit_editor
    if ($LASTEXITCODE -ne 0) { throw "Échec de cargo build --release -p bridge -p unit_editor." }

    New-Item -ItemType Directory -Force -Path "game\bin" | Out-Null
    Copy-Item -Force "target\release\bridge.dll" "game\bin\bridge.dll"

    # 6. Import des ressources Godot si nécessaire
    if (-not (Test-Path "game\.godot\imported")) {
        Step "Import des ressources Godot"
        & $godot --headless --path game --import
        if ($LASTEXITCODE -ne 0) { throw "Échec de l'import Godot." }
    }

    # 7. Export Windows
    Step "Export Windows"
    if (Test-Path "build\windows") { Remove-Item -Recurse -Force "build\windows" }
    New-Item -ItemType Directory -Force -Path "build\windows" | Out-Null
    & $godot --headless --path game --export-release "windows" "../build/windows/Escarmouche.exe"
    if ($LASTEXITCODE -ne 0) { throw "Échec de l'export Godot." }

    $exe = Join-Path $Root "build\windows\Escarmouche.exe"
    if (-not (Test-Path $exe) -or (Get-Item $exe).Length -eq 0) {
        throw "Escarmouche.exe manquant ou vide après l'export."
    }
    Copy-Item -Force "target\release\EscarmoucheUnitEditor.exe" "build\windows\EscarmoucheUnitEditor.exe"

    # 8. Génération de maj.json et maj.cfg (PowerShell pur, identique à tools/manifeste.py)
    Step "Génération de maj.json et maj.cfg"
    $outDir = (Resolve-Path "build\windows").Path
    $rang   = [int64](git log -1 --format=%ct).Trim()
    $ver    = (Select-String '^config/version="(.*)"' "game\project.godot").Matches[0].Groups[1].Value
    $url    = if ($null -eq $MajUrl) { "" } else { $MajUrl.Trim() }

    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $files = [ordered]@{}
        foreach ($f in Get-ChildItem $outDir -File | Where-Object { $_.Name -notin "maj.json", "maj.cfg" } | Sort-Object Name) {
            Write-Host "  hachage : $($f.Name)"
            $d = [IO.File]::ReadAllBytes($f.FullName)
            $cuts = [System.Collections.Generic.HashSet[int64]]::new([int64[]]@(0, $d.LongLength))
            if ($d.Length -ge 40 -and [Text.Encoding]::ASCII.GetString($d, 0, 4) -eq "GDPC") {
                $v = [BitConverter]::ToUInt32($d, 4)
                if ($v -ne 3) { throw "Format PCK $v non géré ($($f.Name))." }
                $base = [int64][BitConverter]::ToUInt64($d, 24)
                $at   = [int64][BitConverter]::ToUInt64($d, 32)
                [void]$cuts.Add($base); [void]$cuts.Add($at)
                $n = [BitConverter]::ToUInt32($d, [int]$at)
                $p = [int]$at + 4
                for ($i = 0; $i -lt $n; $i++) {
                    $l  = [int][BitConverter]::ToUInt32($d, $p)
                    $o  = [int64][BitConverter]::ToUInt64($d, $p + 4 + $l)
                    $sz = [int64][BitConverter]::ToUInt64($d, $p + 12 + $l)
                    $p += 40 + $l
                    [void]$cuts.Add($base + $o); [void]$cuts.Add($base + $o + $sz)
                }
            }
            $c = [int64[]]($cuts | Sort-Object)
            if ($c[$c.Length - 1] -ne $d.LongLength) { throw "$($f.Name) : index incohérent." }

            $blocks = [System.Collections.Generic.List[object]]::new()
            $sum = [int64]0
            for ($i = 0; $i -lt $c.Length - 1; $i++) {
                $len = [int]($c[$i + 1] - $c[$i])
                $h   = [BitConverter]::ToString($sha.ComputeHash($d, [int]$c[$i], $len)).Replace("-", "").ToLowerInvariant().Substring(0, 16)
                $blocks.Add(@($len, $h))
                $sum += $len
            }
            if ($sum -ne $d.LongLength) { throw "$($f.Name) : somme des blocs ($sum) != taille ($($d.LongLength))." }

            $fullHash = [BitConverter]::ToString($sha.ComputeHash($d, 0, $d.Length)).Replace("-", "").ToLowerInvariant()
            $files[$f.Name] = [ordered]@{ size = $d.LongLength; sha256 = $fullHash; blocks = $blocks }
        }
    } finally {
        $sha.Dispose()
    }

    $utf8 = [Text.UTF8Encoding]::new($false)
    $json = ([ordered]@{ build = $rang; version = $ver; files = $files } | ConvertTo-Json -Compress -Depth 6)
    # Sécurité PowerShell 5.1 : garantit que blocks reste un tableau de paires [[taille,"hash"]] même pour 1 seul bloc
    $json = $json -replace '"blocks":\[(\d+,"[0-9a-f]+")\]', '"blocks":[[$1]]'
    if ($json -match '"blocks":\[\d') { throw "Format JSON invalide pour blocks." }

    [IO.File]::WriteAllText((Join-Path $outDir "maj.json"), $json, $utf8)
    $cfg = "; Mise à jour : adresse (http ou https) du dossier où sont publiés maj.json et les fichiers du jeu. Vide : désactivée.`n[maj]`nurl=`"$url`"`n; true : installe sans demander.`nauto=false`n"
    [IO.File]::WriteAllText((Join-Path $outDir "maj.cfg"), $cfg, $utf8)

    # 9. Vérification du lancement du binaire exporté
    if (-not $NoTest) {
        Step "Vérification du lancement de Escarmouche.exe"
        $logFile = Join-Path $env:TEMP ("escarmouche_test_" + [guid]::NewGuid().ToString("N") + ".log")
        try {
            $proc = Start-Process -FilePath $exe -ArgumentList "--headless", "--quit-after", "60", "--log-file", $logFile -PassThru -NoNewWindow
            if (-not $proc.WaitForExit(120000)) {
                $proc.Kill()
                throw "Escarmouche.exe n'a pas quitté dans le délai imparti."
            }
            if (Test-Path $logFile) {
                $log = Get-Content $logFile -Raw
                if ($log -match "SCRIPT ERROR|Cannot get class") {
                    throw "Erreur au lancement de Escarmouche.exe :`n$log"
                }
            }
            Write-Host "  [ok] Escarmouche.exe lancé et quitté proprement (code $($proc.ExitCode))"
        } finally {
            Remove-Item -Force $logFile -ErrorAction SilentlyContinue
        }
    }

    Step "Terminé - version $ver (build $rang)"
    Get-ChildItem $outDir -File | Format-Table Name, @{N="Taille (Mo)";E={[math]::Round($_.Length / 1MB, 2)}} -AutoSize
} finally {
    Pop-Location
}
