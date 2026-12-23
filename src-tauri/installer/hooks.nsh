; Hunnter_VPN NSIS Installer & Uninstaller Branding, Zero-UAC TUN Elevation & Safety Hooks
; Ensures the official turquoise H icon is used for BOTH Setup.exe and Uninstaller,
; registers the elevated Windows Scheduled Task on install so TUN Mode runs automatically
; without UAC prompts on every launch, and guarantees Windows networking & tasks are
; cleanly restored upon uninstall.

!define MUI_UNICON "${TAURIDIR}\icons\icon.ico"

!macro NSIS_HOOK_POSTINSTALL
  ; Register zero-UAC interactive elevated launcher task for permanent Wintun TUN Mode
  nsExec::ExecToLog 'powershell -NoProfile -NonInteractive -WindowStyle Hidden -Command "$$action = New-ScheduledTaskAction -Execute ''$INSTDIR\Hunnter_VPN.exe'' -Argument ''--elevated-launch'' -WorkingDirectory ''$INSTDIR''; $$principal = New-ScheduledTaskPrincipal -UserId $$env:USERNAME -LogonType Interactive -RunLevel Highest; $$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Seconds 0) -MultipleInstances IgnoreNew; Register-ScheduledTask -TaskName ''Hunnter_VPN_Elevated'' -Action $$action -Principal $$principal -Settings $$settings -Force | Out-Null"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Gracefully stop Hunnter_VPN and any bundled VPN core running from $INSTDIR only
  nsExec::ExecToLog 'taskkill /F /IM Hunnter_VPN.exe'
  nsExec::ExecToLog 'powershell -NoProfile -WindowStyle Hidden -Command "Get-CimInstance Win32_Process | Where-Object { $$_.ExecutablePath -like ''$INSTDIR*'' } | ForEach-Object { Stop-Process -Id $$_.ProcessId -Force -ErrorAction SilentlyContinue }"'

  ; Run Hunnter_VPN built-in network recovery if present
  IfFileExists "$INSTDIR\Hunnter_VPN.exe" 0 +2
    nsExec::ExecToLog '"$INSTDIR\Hunnter_VPN.exe" --restore-network'

  ; Remove elevated TUN launcher scheduled task
  nsExec::ExecToLog 'schtasks /Delete /TN "Hunnter_VPN_Elevated" /F'

  ; Belt-and-suspenders: ensure Kill Switch firewall rules are removed
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_BlockOut"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowLoopback"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowLAN"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowServer"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowTun"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowCore"'
  nsExec::ExecToLog 'netsh advfirewall firewall delete rule name="Hunnter_VPN_KillSwitch_AllowDHCP"'

  ; Ensure Windows startup entry is removed
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Hunnter_VPN"
!macroend
