#ifndef Version
  #define Version "1.1.0"
#endif

[Setup]
AppId={{7B1E4C52-9A3D-4F6B-8E21-5C0D9A7F3B64}
AppName=LiveEngine
AppVersion={#Version}
AppPublisher=tz-kevvz
AppPublisherURL=https://github.com/tz-kevvz/LiveEngine
VersionInfoVersion={#Version}
DefaultDirName={localappdata}\Programs\LiveEngine
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
; Tema Aurora
WizardStyle=modern dark
WizardBackImageFile=fondo.png
WizardImageFile=lateral.png
WizardSmallImageFile=pequeno.png
SetupIconFile=..\assets\icono.ico
UninstallDisplayIcon={app}\LiveEngine.exe
UninstallDisplayName=LiveEngine
OutputDir=..\salida
OutputBaseFilename=LiveEngine-Setup
Compression=lzma2
SolidCompression=yes
CloseApplications=no

[Languages]
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "escritorio"; Description: "Crear un acceso directo en el escritorio"; Flags: unchecked

[Files]
Source: "..\salida\LiveEngine.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\salida\MPV-INFO.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\LiveEngine"; Filename: "{app}\LiveEngine.exe"
Name: "{userdesktop}\LiveEngine"; Filename: "{app}\LiveEngine.exe"; Tasks: escritorio

[Run]
Filename: "{app}\LiveEngine.exe"; Description: "Iniciar LiveEngine"; Flags: nowait postinstall skipifsilent

[Code]
// Cierra la app y su reproductor (/T incluye los procesos hijos).
procedure CerrarApp();
var
  Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /T /IM LiveEngine.exe', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CerrarApp();
  Result := '';
end;

procedure CurUninstallStepChanged(Paso: TUninstallStep);
var
  Codigo: Integer;
begin
  if Paso = usUninstall then
  begin
    CerrarApp();
    // Quita el inicio con Windows y restaura el fondo anterior.
    Exec(ExpandConstant('{app}\LiveEngine.exe'), '--desinstalar', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  end;
  if Paso = usPostUninstall then
    if SuppressibleMsgBox('¿Borrar también tu biblioteca, configuración y videos guardados por LiveEngine?',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(ExpandConstant('{localappdata}\LiveEngine'), True, True, True);
end;
