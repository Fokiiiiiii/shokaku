param(
    [Parameter(Mandatory=$true)][string]$Snapshot,
    [string]$Channel = 'yostarjp',
    [Parameter(Mandatory=$true)][string]$Uid,
    [uint32]$AccountId = 190001,
    [string]$Executable = '.\target\release\shokaku.exe',
    [string]$Listen = '127.0.0.1:18080',
    [string]$State = '.\diff-player-state.json'
)
$env:SHOKAKU_SDK_ACCOUNT = "${Channel}:${Uid}:${AccountId}"
$env:SHOKAKU_LOGIN_SNAPSHOT = (Resolve-Path $Snapshot).Path
$env:SHOKAKU_PLAYER_STATE = [System.IO.Path]::GetFullPath($State)
& $Executable $Listen JP
