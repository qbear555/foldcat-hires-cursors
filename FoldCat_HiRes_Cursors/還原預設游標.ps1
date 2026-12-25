$ErrorActionPreference = "Stop"

$curKey = "HKCU:\Control Panel\Cursors"
$names = "Arrow","Help","AppStarting","Wait","Crosshair","IBeam","NWPen","No","SizeNS","SizeWE","SizeNWSE","SizeNESW","SizeAll","UpArrow","Hand"
foreach ($n in $names) {
    Set-ItemProperty -Path $curKey -Name $n -Value "" -Type ExpandString
}
Set-ItemProperty -Path $curKey -Name "(Default)" -Value "Windows 預設"
Set-ItemProperty -Path $curKey -Name "Scheme Source" -Value 2 -Type DWord

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class CursorRefresh {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SystemParametersInfo(uint uiAction, uint uiParam, IntPtr pvParam, uint fWinIni);
}
"@
[void][CursorRefresh]::SystemParametersInfo(0x0057, 0, [IntPtr]::Zero, 0x03)

Write-Host "已還原 Windows 預設滑鼠游標！" -ForegroundColor Yellow