# Installs Nyx for the current user. No administrator rights needed.
#   irm https://raw.githubusercontent.com/gustavocoimbradev/nyx/main/install.ps1 | iex

function Install-Nyx {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $folder = "$env:LOCALAPPDATA\Programs\Nyx"
    $exe = "$folder\nyx.exe"
    $new = "$folder\nyx-new.exe"
    $old = "$folder\nyx-old.exe"
    $menu = "$([Environment]::GetFolderPath('Programs'))\Nyx.lnk"
    $classes = 'HKCU:\Software\Classes'
    $entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Nyx'

    Write-Host 'Downloading Nyx...'
    New-Item -ItemType Directory -Force $folder | Out-Null
    Invoke-WebRequest -UseBasicParsing 'https://github.com/gustavocoimbradev/nyx/releases/latest/download/nyx.exe' -OutFile $new

    # A program that is open can't be replaced, but it can be renamed.
    Remove-Item $old -Force -ErrorAction SilentlyContinue
    if (Test-Path $old) { $old = "$folder\nyx-old-$(Get-Random).exe" }
    if (Test-Path $exe) { Move-Item $exe $old -Force }
    Move-Item $new $exe
    Remove-Item "$folder\nyx-old*.exe" -Force -ErrorAction SilentlyContinue

    # Nyx draws its windows with WebView2, which most Windows computers already have.
    $id = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $webview = 'HKLM:\SOFTWARE\WOW6432Node', 'HKLM:\SOFTWARE', 'HKCU:\Software' | ForEach-Object {
        (Get-ItemProperty "$_\Microsoft\EdgeUpdate\Clients\$id" -ErrorAction SilentlyContinue).pv
    } | Where-Object { $_ -and $_ -ne '0.0.0.0' }
    if (-not $webview) {
        Write-Host 'Installing Microsoft WebView2...'
        $setup = "$env:TEMP\MicrosoftEdgeWebview2Setup.exe"
        Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $setup
        Start-Process $setup '/silent /install' -Wait
        Remove-Item $setup -Force -ErrorAction SilentlyContinue
    }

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

    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($menu)
    $link.TargetPath = $exe
    $link.Save()

    # Lets Windows remove it from Settings > Apps. The data of the apps is kept.
    $quoted = ("$classes\.nyx", "$classes\Nyx.App", $entry, $menu, $folder | ForEach-Object { "'" + $_.Replace("'", "''") + "'" }) -join ','
    $version = (Get-Item $exe).VersionInfo.ProductVersion
    Set-ItemProperty $entry 'DisplayName' 'Nyx'
    Set-ItemProperty $entry 'DisplayVersion' "$version"
    Set-ItemProperty $entry 'DisplayIcon' $exe
    Set-ItemProperty $entry 'Publisher' 'Gustavo Coimbra'
    Set-ItemProperty $entry 'InstallLocation' $folder
    Set-ItemProperty $entry 'UninstallString' "powershell.exe -NoProfile -WindowStyle Hidden -Command `"Remove-Item -Recurse -Force -LiteralPath $quoted`""
    Set-ItemProperty $entry 'NoModify' 1 -Type DWord
    Set-ItemProperty $entry 'NoRepair' 1 -Type DWord

    Write-Host "Nyx $version is installed. Double-click any .nyx file to open it." -ForegroundColor Green
}

try { Install-Nyx } catch { Write-Host "Nyx could not be installed: $($_.Exception.Message)" -ForegroundColor Red }
