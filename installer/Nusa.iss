[Setup]
AppId=NusaDynamic.Muhafaizz
AppName=Nusa Island
AppVersion=0.2.0-beta.1
VersionInfoVersion=0.2.0.1
AppPublisher=Muhafaizz
AppPublisherURL=https://github.com/Muhafaizz/NusaDynamic
AppSupportURL=https://github.com/Muhafaizz/NusaDynamic/issues
DefaultDirName={localappdata}\Programs\Nusa Island
DefaultGroupName=Nusa Island
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
OutputDir=..\artifacts
OutputBaseFilename=Nusa-Setup-x64
Compression=zip/fast
SolidCompression=no
WizardStyle=modern
UninstallDisplayIcon={app}\Nusa.exe
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Tasks]
Name: "desktopicon"; Description: "Buat pintasan desktop"; Flags: unchecked

[Files]
Source: "..\artifacts\portable\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Nusa Island"; Filename: "{app}\Nusa.exe"
Name: "{userdesktop}\Nusa Island"; Filename: "{app}\Nusa.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Nusa.exe"; Description: "Jalankan Nusa Island"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command: string;
begin
  if CurUninstallStep = usUninstall then
    if RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'NusaIsland', Command) then
      if CompareText(Command, '"' + ExpandConstant('{app}\Nusa.exe') + '"') = 0 then
        RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'NusaIsland');
end;
