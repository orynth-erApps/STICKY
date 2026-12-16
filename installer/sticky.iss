#define AppVersion "0.8.1"

[Setup]
AppId={{9A4BBF77-465B-48EF-9D5E-51691C582099}
AppName=Sticky
AppVersion={#AppVersion}
AppPublisher=Sticky
DefaultDirName={localappdata}\Programs\Sticky
DefaultGroupName=Sticky
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
UninstallDisplayIcon={app}\Sticky.exe
SetupIconFile=..\assets\sticky.ico
OutputDir=..\dist
OutputBaseFilename=Sticky-Setup-{#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\sticky.exe"; DestDir: "{app}"; DestName: "Sticky.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Sticky"; Filename: "{app}\Sticky.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Sticky"; Filename: "{app}\Sticky.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\Sticky.exe"; Description: "{cm:LaunchProgram,Sticky}"; Flags: nowait postinstall skipifsilent
