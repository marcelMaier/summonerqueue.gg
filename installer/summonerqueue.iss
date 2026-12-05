#ifndef MyAppVersion
  #define MyAppVersion "0.0.3"
#endif

[Setup]
AppId={{8F6E1D9C-4B3A-4E2F-9A7B-12C8E4F7A901}
AppName=SummonerQueue
AppVersion={#MyAppVersion}
AppPublisher=SummonerQueue Open Source
AppPublisherURL=https://github.com/marcelMaier/summonerqueue.gg
AppSupportURL=https://github.com/marcelMaier/summonerqueue.gg/issues
DefaultDirName={localappdata}\Programs\SummonerQueue
DefaultGroupName=SummonerQueue
PrivilegesRequired=lowest
OutputDir=..\release-assets
OutputBaseFilename=SummonerQueue-v{#MyAppVersion}-windows-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\SummonerQueue.exe
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
english.AutoStartTask=Start SummonerQueue automatically with Windows
german.AutoStartTask=SummonerQueue automatisch mit Windows starten
french.AutoStartTask=Lancer SummonerQueue automatiquement avec Windows
spanish.AutoStartTask=Iniciar SummonerQueue automáticamente con Windows

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "{cm:AutoStartTask}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\desktop\target\release\summonerqueue-desktop.exe"; DestDir: "{app}"; DestName: "SummonerQueue.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\SummonerQueue"; Filename: "{app}\SummonerQueue.exe"
Name: "{group}\{cm:UninstallProgram,SummonerQueue}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\SummonerQueue"; Filename: "{app}\SummonerQueue.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SummonerQueue"; ValueData: """{app}\SummonerQueue.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\SummonerQueue.exe"; Description: "{cm:LaunchProgram,SummonerQueue}"; Flags: nowait postinstall skipifsilent
