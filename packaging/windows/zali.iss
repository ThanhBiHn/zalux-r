; Inno Setup 6 installer script for Zali (Windows x64 user-level install — zero UAC required)
; Installs for the current user under %LOCALAPPDATA%\Programs\Zali.

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif

[Setup]
AppId={{2D420A55-5560-4A52-8127-6BB1C85F9344}
AppName=Zali
AppVersion={#MyAppVersion}
AppVerName=Zali {#MyAppVersion}
AppPublisher=Zalux Contributors
AppPublisherURL=https://github.com/ThanhBiHn/zalux-r
AppSupportURL=https://github.com/ThanhBiHn/zalux-r/issues
DefaultDirName={autopf}\Zali
DefaultGroupName=Zali
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\dist
OutputBaseFilename=Zali-Setup-x64
SetupIconFile=..\..\assets\zali.ico
UninstallDisplayIcon={app}\zali.exe
UninstallDisplayName=Zali
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\zali.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\zali.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\zali.png"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\zali-windows-x64\bin\ffmpeg.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "..\..\dist\zali-windows-x64\bin\ffprobe.exe"; DestDir: "{app}\bin"; Flags: ignoreversion
Source: "..\..\dist\zali-windows-x64\bin\FFMPEG-LICENSE.txt"; DestDir: "{app}\bin"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\Zali"; Filename: "{app}\zali.exe"; IconFilename: "{app}\zali.ico"; AppUserModelID: "io.zali.Zali"
Name: "{autodesktop}\Zali"; Filename: "{app}\zali.exe"; IconFilename: "{app}\zali.ico"; AppUserModelID: "io.zali.Zali"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\io.zali.Zali"; ValueType: string; ValueName: "DisplayName"; ValueData: "Zali"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\io.zali.Zali"; ValueType: string; ValueName: "IconUri"; ValueData: "{app}\zali.png"; Flags: uninsdeletekey

[Run]
Filename: "{app}\zali.exe"; Description: "{cm:LaunchProgram,Zali}"; Flags: nowait postinstall skipifsilent runasoriginaluser
