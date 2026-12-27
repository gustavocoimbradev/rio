# Installs Rio for the current user. No administrator rights needed.
#   irm https://raw.githubusercontent.com/gustavocoimbradev/rio-lang/main/install.ps1 | iex

# Rio draws its windows with WebView2, which most Windows computers already have.
function Test-RioWebView {
    $id = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $found = 'HKLM:\SOFTWARE\WOW6432Node', 'HKLM:\SOFTWARE', 'HKCU:\Software' | ForEach-Object {
        (Get-ItemProperty "$_\Microsoft\EdgeUpdate\Clients\$id" -ErrorAction SilentlyContinue).pv
    } | Where-Object { $_ -and $_ -ne '0.0.0.0' }
    [bool]$found
}

function Install-RioWebView {
    $setup = "$env:TEMP\MicrosoftEdgeWebview2Setup.exe"
    Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $setup
    Start-Process $setup '/silent /install' -Wait
    Remove-Item $setup -Force -ErrorAction SilentlyContinue
}

# What the command above does: downloads Rio and opens its installer, in the colors of its logo.
function Start-RioSetup {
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
        Write-Host "   $indigo$cream   R    $off   ${bold}Rio$off"
        Write-Host "   $indigo        $off   ${amber}Made for vibe coders$off"
    } else {
        Write-Host '   Rio'
        Write-Host '   Made for vibe coders'
    }
    Write-Host ''

    $temp = Join-Path $env:TEMP "rio-setup-$(Get-Random)"
    $file = Join-Path $temp 'rio.exe'
    $exe = "$env:LOCALAPPDATA\Programs\Rio\rio.exe"
    New-Item -ItemType Directory -Force $temp | Out-Null
    try {
        $request = [Net.WebRequest]::Create('https://github.com/gustavocoimbradev/rio-lang/releases/latest/download/rio.exe')
        $request.UserAgent = 'Rio setup'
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
        & $step "Downloaded Rio $version"

        if (-not (Test-RioWebView)) {
            Write-Host -NoNewline '   Getting Microsoft WebView2, which draws the windows...'
            Install-RioWebView
            Write-Host -NoNewline ("`r" + (' ' * 60) + "`r")
            & $step 'Microsoft WebView2 is ready'
        }

        $before = if (Test-Path $exe) { (Get-Item $exe).LastWriteTimeUtc } else { $null }
        Write-Host "   ${bold}The installer is open.$off Click Install in its window."
        # Only the installer itself is waited for, not the Rio it opens at the end.
        (Start-Process $file '--install' -PassThru).WaitForExit()

        $now = if (Test-Path $exe) { (Get-Item $exe).LastWriteTimeUtc } else { $null }
        if ($now -and $now -ne $before) {
            & $step "Rio $version is installed. It is in the Start menu, and .rio files open with a double-click."
        } else {
            Write-Host "   ${soft}Rio wasn't installed. Run the command again whenever you want.$off"
        }
    } finally {
        Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host ''
}

try { Start-RioSetup } catch { Write-Host "   Rio could not be installed: $($_.Exception.Message)" -ForegroundColor Red }
