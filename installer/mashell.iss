; Installer Mashell (D40, D42). Dikompilasi CI dengan Inno Setup 6:
;   ISCC /DAppVersion=x.y.z installer\mashell.iss   (butuh dist\mashell.exe)
; Hasilnya dist\Mashell-Setup.exe. Pasang per-pengguna, tanpa admin.

#ifndef AppVersion
  #error AppVersion belum diisi (pakai /DAppVersion=x.y.z)
#endif

[Setup]
; AppId JANGAN pernah diubah: dipakai untuk mengenali pemasangan lama saat diperbarui.
AppId={{DFEC7014-FF9B-40BD-99CC-E2237D28A24F}
AppName=Mashell
AppVersion={#AppVersion}
AppPublisher=bimofakot
AppPublisherURL=https://github.com/bimofakot/Mashell
DefaultDirName={localappdata}\Programs\Mashell
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
UninstallDisplayName=Mashell
UninstallDisplayIcon={app}\mashell.exe
OutputDir=..\dist
OutputBaseFilename=Mashell-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "autostart"; Description: "Jalankan Mashell saat masuk Windows"; Flags: unchecked
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "..\dist\mashell.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Mashell"; Filename: "{app}\mashell.exe"
Name: "{autodesktop}\Mashell"; Filename: "{app}\mashell.exe"; Tasks: desktopicon

[Registry]
; Autostart opt-in (D27). Penghapusannya diurus di [Code].
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Mashell"; ValueData: """{app}\mashell.exe"""; Tasks: autostart

[Run]
Filename: "{app}\mashell.exe"; Description: "{cm:LaunchProgram,Mashell}"; Flags: nowait postinstall skipifsilent
; Pemasangan senyap (pembaruan, D41): jalankan lagi setelah selesai.
Filename: "{app}\mashell.exe"; Flags: nowait; Check: WizardSilent

[UninstallDelete]
; Sisa pembaruan tukar exe.
Type: files; Name: "{app}\mashell.exe.old"
Type: files; Name: "{app}\mashell.exe.new"
Type: dirifempty; Name: "{app}"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

procedure StopMashell;
var
  Code: Integer;
begin
  { Gagal karena tidak ada proses bukan masalah, jadi kode keluar diabaikan. }
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM mashell.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopMashell;
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    StopMashell;
    RegDeleteValue(HKEY_CURRENT_USER, RunKey, 'Mashell');
  end;
  { Data pengguna: tanya dulu, bawaan TIDAK. Uninstall senyap selalu menyimpannya (D42). }
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    if MsgBox('Hapus juga pengaturan dan log Mashell?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    begin
      DelTree(ExpandConstant('{localappdata}\Mashell'), True, True, True);
      DelTree(ExpandConstant('{userappdata}\Mashell'), True, True, True);
    end;
end;
