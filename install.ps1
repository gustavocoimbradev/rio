# Installs Nyx for the current user. No administrator rights needed.
#   irm https://raw.githubusercontent.com/gustavocoimbradev/nyx/main/install.ps1 | iex

# Nyx draws its windows with WebView2, which most Windows computers already have.
function Test-NyxWebView {
    $id = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $found = 'HKLM:\SOFTWARE\WOW6432Node', 'HKLM:\SOFTWARE', 'HKCU:\Software' | ForEach-Object {
        (Get-ItemProperty "$_\Microsoft\EdgeUpdate\Clients\$id" -ErrorAction SilentlyContinue).pv
    } | Where-Object { $_ -and $_ -ne '0.0.0.0' }
    [bool]$found
}

function Install-NyxWebView {
    $setup = "$env:TEMP\MicrosoftEdgeWebview2Setup.exe"
    Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $setup
    Start-Process $setup '/silent /install' -Wait
    Remove-Item $setup -Force -ErrorAction SilentlyContinue
}

# Puts Nyx in its place and tells Windows about it. With -From it uses that copy, without it downloads one.
function Install-Nyx {
    param([string]$From, [switch]$Desktop)
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $folder = "$env:LOCALAPPDATA\Programs\Nyx"
    $exe = "$folder\nyx.exe"
    $new = "$folder\nyx-new.exe"
    $old = "$folder\nyx-old.exe"
    $menu = "$([Environment]::GetFolderPath('Programs'))\Nyx.lnk"
    $desk = "$([Environment]::GetFolderPath('Desktop'))\Nyx.lnk"
    $classes = 'HKCU:\Software\Classes'
    $entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Nyx'

    New-Item -ItemType Directory -Force $folder | Out-Null
    if ($From) {
        Copy-Item -LiteralPath $From -Destination $new -Force
    } else {
        Invoke-WebRequest -UseBasicParsing 'https://github.com/gustavocoimbradev/nyx/releases/latest/download/nyx.exe' -OutFile $new
    }

    # A program that is open can't be replaced, but it can be renamed.
    Remove-Item $old -Force -ErrorAction SilentlyContinue
    if (Test-Path $old) { $old = "$folder\nyx-old-$(Get-Random).exe" }
    if (Test-Path $exe) { Move-Item $exe $old -Force }
    Move-Item $new $exe
    Remove-Item "$folder\nyx-old*.exe" -Force -ErrorAction SilentlyContinue

    if (-not (Test-NyxWebView)) { Install-NyxWebView }

    # Double-clicking a .nyx file opens it.
    foreach ($key in "$classes\.nyx", "$classes\Nyx.App\DefaultIcon", "$classes\Nyx.App\shell\open\command", $entry) {
        if (-not (Test-Path $key)) { New-Item $key -Force | Out-Null }
    }
    Set-ItemProperty "$classes\.nyx" '(default)' 'Nyx.App'
    Set-ItemProperty "$classes\Nyx.App" '(default)' 'Nyx app'
    Set-ItemProperty "$classes\Nyx.App\DefaultIcon" '(default)' "$exe,0"
    Set-ItemProperty "$classes\Nyx.App\shell\open\command" '(default)' "`"$exe`" `"%1`""
    Add-Type -Namespace Nyx -Name Shell -MemberDefinition '[DllImport("shell32.dll")] public static extern void SHChangeNotify(int e, int f, IntPtr a, IntPtr b);'
    [Nyx.Shell]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)

    $shell = New-Object -ComObject WScript.Shell
    $places = @($menu)
    if ($Desktop) { $places += $desk }
    foreach ($place in $places) {
        $link = $shell.CreateShortcut($place)
        $link.TargetPath = $exe
        $link.Description = 'Made for vibe coders'
        $link.Save()
    }

    # Lets Windows remove it from Settings > Apps. The data of the apps is kept.
    $quoted = ("$classes\.nyx", "$classes\Nyx.App", $entry, $menu, $desk, $folder | ForEach-Object { "'" + $_.Replace("'", "''") + "'" }) -join ','
    $version = (Get-Item $exe).VersionInfo.ProductVersion
    Set-ItemProperty $entry 'DisplayName' 'Nyx'
    Set-ItemProperty $entry 'DisplayVersion' "$version"
    Set-ItemProperty $entry 'DisplayIcon' $exe
    Set-ItemProperty $entry 'Publisher' 'Gustavo Coimbra'
    Set-ItemProperty $entry 'InstallLocation' $folder
    Set-ItemProperty $entry 'UninstallString' "powershell.exe -NoProfile -WindowStyle Hidden -Command `"Remove-Item -Recurse -Force -ErrorAction SilentlyContinue -LiteralPath $quoted`""
    Set-ItemProperty $entry 'NoModify' 1 -Type DWord
    Set-ItemProperty $entry 'NoRepair' 1 -Type DWord
}

# What the command above does: downloads Nyx and opens its installer, in the colors of its logo.
function Start-NyxSetup {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    # Colors only where the window knows how to show them.
    $e = [char]27
    $color = [bool]$Host.UI.SupportsVirtualTerminal
    $paint = { param($code) if ($color) { "$e[$code" + 'm' } else { '' } }
    $indigo = & $paint '48;2;58;63;134'
    $cream = & $paint '1;38;2;251;246;236'
    $amber = & $paint '38;2;244;189;87'
    $soft = & $paint '38;2;140;140;140'
    $good = & $paint '38;2;90;180;120'
    $bold = & $paint '1'
    $off = & $paint '0'
    $done = if ($color) { (& $paint '48;2;244;189;87') + ' ' + $off } else { '#' }
    $left = if ($color) { (& $paint '48;2;70;70;70') + ' ' + $off } else { '-' }
    $step = { param($text) Write-Host "   $good+$off $text" }

    Write-Host ''
    if ($color) {
        Write-Host "   $indigo$amber      $([char]0x2022) $off"
        Write-Host "   $indigo$cream   N    $off   ${bold}Nyx$off"
        Write-Host "   $indigo        $off   ${amber}Made for vibe coders$off"
    } else {
        Write-Host '   Nyx'
        Write-Host '   Made for vibe coders'
    }
    Write-Host ''

    $temp = Join-Path $env:TEMP "nyx-setup-$(Get-Random)"
    $file = Join-Path $temp 'nyx.exe'
    $exe = "$env:LOCALAPPDATA\Programs\Nyx\nyx.exe"
    New-Item -ItemType Directory -Force $temp | Out-Null
    try {
        $request = [Net.WebRequest]::Create('https://github.com/gustavocoimbradev/nyx/releases/latest/download/nyx.exe')
        $request.UserAgent = 'Nyx setup'
        $answer = $request.GetResponse()
        $total = $answer.ContentLength
        $in = $answer.GetResponseStream()
        $out = [IO.File]::Create($file)
        try {
            $buffer = New-Object byte[] 262144
            $got = 0
            $shown = -1
            while (($n = $in.Read($buffer, 0, $buffer.Length)) -gt 0) {
                $out.Write($buffer, 0, $n)
                $got += $n
                $part = if ($total -gt 0) { [int][Math]::Floor(28 * $got / $total) } else { 0 }
                if ($part -ne $shown) {
                    $shown = $part
                    $percent = if ($total -gt 0) { '{0,3}%' -f [int](100 * $got / $total) } else { '' }
                    Write-Host -NoNewline ("`r   Downloading  " + ($done * $part) + ($left * (28 - $part)) + "  $percent")
                }
            }
        } finally {
            $out.Close()
            $in.Close()
            $answer.Close()
        }
        Write-Host -NoNewline ("`r" + (' ' * 60) + "`r")
        $version = (Get-Item $file).VersionInfo.ProductVersion
        & $step "Downloaded Nyx $version"

        if (-not (Test-NyxWebView)) {
            Write-Host -NoNewline '   Getting Microsoft WebView2, which draws the windows...'
            Install-NyxWebView
            Write-Host -NoNewline ("`r" + (' ' * 60) + "`r")
            & $step 'Microsoft WebView2 is ready'
        }

        $before = if (Test-Path $exe) { (Get-Item $exe).LastWriteTimeUtc } else { $null }
        Write-Host "   ${bold}The installer is open.$off Click Install in its window."
        # Only the installer itself is waited for, not the Nyx it opens at the end.
        (Start-Process $file '--install' -PassThru).WaitForExit()

        $now = if (Test-Path $exe) { (Get-Item $exe).LastWriteTimeUtc } else { $null }
        if ($now -and $now -ne $before) {
            & $step "Nyx $version is installed. It is in the Start menu, and .nyx files open with a double-click."
        } else {
            Write-Host "   ${soft}Nyx wasn't installed. Run the command again whenever you want.$off"
        }
    } finally {
        Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host ''
}

# Nyx runs this same file when it installs from its own window, and then only wants the functions.
if (-not $NyxSetup) {
    try { Start-NyxSetup } catch { Write-Host "   Nyx could not be installed: $($_.Exception.Message)" -ForegroundColor Red }
}
