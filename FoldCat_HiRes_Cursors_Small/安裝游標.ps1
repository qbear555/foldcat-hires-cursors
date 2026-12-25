$ErrorActionPreference = "Stop"

$srcDir = $PSScriptRoot
$dstDir = Join-Path $env:LOCALAPPDATA "Cursors\FoldCatHiRes_Small"
$schemeName = "摺耳貓 小頭版 (高解析度)"

New-Item -ItemType Directory -Force -Path $dstDir | Out-Null
Copy-Item -Path (Join-Path $srcDir "*.ani") -Destination $dstDir -Force

$map = [ordered]@{
    Arrow       = "Arrow.ani"
    Help        = "Help.ani"
    AppStarting = "AppStarting.ani"
    Wait        = "Wait.ani"
    Crosshair   = "Cross.ani"
    IBeam       = "IBeam.ani"
    NWPen       = "Handwriting.ani"
    No          = "NO.ani"
    SizeNS      = "SizeNS.ani"
    SizeWE      = "SizeWE.ani"
    SizeNWSE    = "SizeNWSE.ani"
    SizeNESW    = "SizeNESW.ani"
    SizeAll     = "SizeAll.ani"
    UpArrow     = "UpArrow.ani"
    Hand        = "Hand.ani"
}

$curKey = "HKCU:\Control Panel\Cursors"
$schemeKey = "HKCU:\Control Panel\Cursors\Schemes"
if (-not (Test-Path $schemeKey)) { New-Item -Path $schemeKey -Force | Out-Null }

$schemePaths = @()
foreach ($k in $map.Keys) {
    $full = Join-Path $dstDir $map[$k]
    Set-ItemProperty -Path $curKey -Name $k -Value $full -Type ExpandString
    $schemePaths += $full
}
Set-ItemProperty -Path $curKey -Name "(Default)" -Value $schemeName
Set-ItemProperty -Path $curKey -Name "Scheme Source" -Value 1 -Type DWord
Set-ItemProperty -Path $schemeKey -Name $schemeName -Value ($schemePaths -join ",") -Type String

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class CursorRefresh {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SystemParametersInfo(uint uiAction, uint uiParam, IntPtr pvParam, uint fWinIni);
}
"@
[void][CursorRefresh]::SystemParametersInfo(0x0057, 0, [IntPtr]::Zero, 0x03)

Write-Host "已安裝並套用「$schemeName」滑鼠游標！" -ForegroundColor Green
Write-Host "游標檔案位置：$dstDir"
Write-Host "若覺得大小需要微調，請前往：設定 → 協助工具 → 滑鼠指標與觸控"