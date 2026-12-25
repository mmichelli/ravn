; The Windows installer (Inno Setup).  Built by CI from the published app in "out":
;   iscc /DVersion=0.1.0 packaging\windows\installer.iss
; Installs for the current user, no administrator rights needed.
#ifndef Version
  #define Version "0.1.0"
#endif
[Setup]
AppId={{5EAD0B6B-A039-4D7E-99F8-F7C4547F072D}
AppName=Ravn
AppVersion={#Version}
AppPublisher=Ravn
AppPublisherURL=https://ravn.michelli.no
DefaultDirName={autopf}\Ravn
DefaultGroupName=Ravn
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\..\target
OutputBaseFilename=Ravn-Setup
SetupIconFile=ravn.ico
UninstallDisplayIcon={app}\Ravn.exe
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
; Explorer is told of the new kind of file at once.
ChangesAssociations=yes

[Files]
Source: "..\..\out\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Ravn"; Filename: "{app}\Ravn.exe"
Name: "{autodesktop}\Ravn"; Filename: "{app}\Ravn.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Put a shortcut on the desktop"; Flags: unchecked

[Registry]
; A transcript opens in Ravn.
Root: HKA; Subkey: "Software\Classes\.ravn"; ValueType: string; ValueData: "Ravn.Transcript"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\Ravn.Transcript"; ValueType: string; ValueData: "Ravn transcript"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Ravn.Transcript\DefaultIcon"; ValueType: string; ValueData: "{app}\Ravn.exe,0"
Root: HKA; Subkey: "Software\Classes\Ravn.Transcript\shell\open\command"; ValueType: string; ValueData: """{app}\Ravn.exe"" ""%1"""
; Recordings and subtitles keep the program they have, and offer Ravn under "Open with".
Root: HKA; Subkey: "Software\Classes\Applications\Ravn.exe\shell\open\command"; ValueType: string; ValueData: """{app}\Ravn.exe"" ""%1"""; Flags: uninsdeletekey

[Run]
Filename: "{app}\Ravn.exe"; Description: "Start Ravn"; Flags: nowait postinstall skipifsilent
