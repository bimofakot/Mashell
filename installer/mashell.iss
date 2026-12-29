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
Name: "{autoprograms}\Mashell"; Filename: "{app}\mashell.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Mashell"; Filename: "{app}\mashell.exe"; WorkingDir: "{app}"; Tasks: desktopicon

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

{ Sinyal keluar (D43). Nama event harus sama dengan src/win/instance.rs. Dinyalakan langsung dari
  sini, bukan lewat "mashell.exe --quit", karena exe lama tidak mengenal argumen itu. }
function OpenEvent(DesiredAccess: Cardinal; InheritHandle: BOOL; Name: String): THandle;
  external 'OpenEventW@kernel32.dll stdcall';
function SetEvent(Handle: THandle): BOOL;
  external 'SetEvent@kernel32.dll stdcall';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

procedure RequestQuit;
var
  Handle: THandle;
  I: Integer;
begin
  Handle := OpenEvent($0002, False, 'Local\MashellQuit');
  if Handle = 0 then
    Exit;
  SetEvent(Handle);
  CloseHandle(Handle);
  { Tunggu sampai 5 detik: event hilang saat prosesnya selesai. }
  for I := 1 to 50 do
  begin
    Sleep(100);
    Handle := OpenEvent($0002, False, 'Local\MashellQuit');
    if Handle = 0 then
      Break;
    CloseHandle(Handle);
  end;
end;

procedure StopMashell;
var
  Code: Integer;
begin
  RequestQuit;
  Sleep(500);
  { Cadangan bila masih ada yang tersisa. Gagal karena tidak ada proses bukan masalah. }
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
