param(
    [switch]$NoBuild,
    [switch]$NoEmulator,
    [switch]$Offline,
    [switch]$Stop,
    [switch]$NoUpdate,
    [switch]$FrameLog
)

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$work = Join-Path $root '.shokaku'
$pidFile = Join-Path $work 'processes.json'
$emulatorFile = Join-Path $work 'emulator.json'

function Get-RecordedProcess($Record) {
    $process = Get-Process -Id $Record.id -ErrorAction SilentlyContinue
    if ($process -and $process.ProcessName -eq $Record.name -and
        $process.StartTime.ToUniversalTime().Ticks -eq [long]$Record.started) {
        return $process
    }
}

function Stop-RecordedProcesses($Records) {
    foreach ($record in $Records) {
        $process = Get-RecordedProcess $record
        if ($process) {
            Stop-Process -InputObject $process
            if (-not $process.WaitForExit(5000)) {
                throw "PID $($record.id) の停止を確認できませんでした。"
            }
        }
    }
}

function Find-Tool([string]$Name) {
    $tool = Get-Command -Name $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $tool) { throw "$Name が見つかりません。PATH を確認してください。" }
    return $tool.Source
}

function Resolve-LocalPath([string]$Path) {
    return [IO.Path]::GetFullPath($Path, $root)
}

function Start-Background([string]$Executable, [string[]]$Arguments, [string]$LogName) {
    $quotedArguments = $Arguments | ForEach-Object { '"' + ($_ -replace '(\\+)$', '$1$1') + '"' }
    Start-Process -FilePath $Executable -ArgumentList $quotedArguments -WorkingDirectory $root -WindowStyle Hidden -PassThru `
        -RedirectStandardOutput (Join-Path $work "$LogName.out.log") `
        -RedirectStandardError (Join-Path $work "$LogName.err.log")
}

function Wait-Until($Process, [scriptblock]$Ready, [int]$Seconds, [string]$Failure) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt $Seconds) {
        if ($Process.HasExited) { throw "$Failure (終了コード $($Process.ExitCode))" }
        if (& $Ready) { return }
        Start-Sleep -Milliseconds 250
    }
    throw "$Failure (タイムアウト)"
}

function Test-Listener([int]$Port) {
    $client = [Net.Sockets.TcpClient]::new()
    try {
        $client.Connect([Net.IPAddress]::Loopback, $Port)
        return $true
    } catch [Net.Sockets.SocketException] {
        return $false
    } finally {
        $client.Dispose()
    }
}

function Show-DataUpdate([string]$Log) {
    if (Test-Path -LiteralPath $Log -PathType Leaf) {
        Get-Content -LiteralPath $Log -Encoding utf8 |
            Where-Object { $_.StartsWith('data-update:', [StringComparison]::Ordinal) } |
            Write-Host
    }
}

function Invoke-Adb([string[]]$Arguments, [switch]$Probe) {
    $startInfo = [Diagnostics.ProcessStartInfo]::new($adb)
    $startInfo.UseShellExecute = $false
    $startInfo.CreateNoWindow = $true
    $startInfo.RedirectStandardOutput = $true
    $startInfo.RedirectStandardError = $true
    foreach ($arg in (@('-s', $config.adbSerial) + $Arguments)) {
        $startInfo.ArgumentList.Add($arg)
    }
    $process = [Diagnostics.Process]::Start($startInfo)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if (-not $process.WaitForExit(60000)) {
            $process.Kill()
            if ($Probe) { return }
            throw "adb が 60 秒以内に応答しませんでした: $($Arguments -join ' ')"
        }
        if ($process.ExitCode -ne 0) {
            if ($Probe) { return }
            throw "adb: $($stderr.GetAwaiter().GetResult().Trim())"
        }
        return $stdout.GetAwaiter().GetResult().Trim()
    } finally {
        $process.Dispose()
    }
}

function Get-CertificateHash([string]$Path) {
    $pem = Get-Content -LiteralPath $Path -Raw
    $base64 = $pem -replace '-----BEGIN CERTIFICATE-----|-----END CERTIFICATE-----|\s', ''
    $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new([Convert]::FromBase64String($base64))
    $md5 = [Security.Cryptography.MD5]::Create()
    try {
        $digest = $md5.ComputeHash($cert.SubjectName.RawData)
        return '{0:x2}{1:x2}{2:x2}{3:x2}' -f $digest[3], $digest[2], $digest[1], $digest[0]
    } finally {
        $md5.Dispose()
        $cert.Dispose()
    }
}

$children = @()
$started = @()
$ownsPidFile = $false
try {
    $records = @()
    if (Test-Path -LiteralPath $pidFile) {
        $records = @(Get-Content -LiteralPath $pidFile -Raw | ConvertFrom-Json)
    }
    if ($Stop) {
        Stop-RecordedProcesses $records
        if (Test-Path -LiteralPath $pidFile) { Remove-Item -LiteralPath $pidFile }
        if (Test-Path -LiteralPath $emulatorFile) {
            $emulator = Get-Content -LiteralPath $emulatorFile -Raw | ConvertFrom-Json
            $adb = $emulator.adb
            $config = @{ adbSerial = $emulator.serial }
            if (Invoke-Adb -Arguments @('get-state') -Probe) {
                $null = Invoke-Adb -Arguments @('shell', 'settings', 'put', 'global', 'http_proxy', ':0')
                $null = Invoke-Adb -Arguments @('shell', "su -c 'iptables -t nat -F OUTPUT'") -Probe
                Remove-Item -LiteralPath $emulatorFile
            } else {
                Write-Warning 'エミュレータに接続できないため、プロキシ設定は残っています。起動してから stop.bat を再実行してください。'
            }
        }
        return
    }
    foreach ($record in $records) {
        if (Get-RecordedProcess $record) {
            throw '起動済みです。停止する場合は stop.bat を使ってください。'
        }
    }

    $config = @{
        sdkUid = '1234567890'
        commanderId = 190001
        advertise = '172.16.1.2:18080'
        proxyPort = 8080
        port = 18080
        adminPort = 18081
        snapshot = $null
        state = '.shokaku/state/state.json'
        gameData = '.shokaku/data/amagi-data/JP'
        luaDir = $null
        mitmConf = '.shokaku/mitm-conf'
        ldplayerDir = $null
        adbSerial = 'emulator-5554'
    }
    $local = @{}
    $configPath = Join-Path $root 'config.local.json'
    if (Test-Path -LiteralPath $configPath -PathType Leaf) {
        $local = Get-Content -LiteralPath $configPath -Raw | ConvertFrom-Json -AsHashtable
        foreach ($key in @($config.Keys)) {
            if ($local.Contains($key)) { $config[$key] = $local[$key] }
        }
    }
    foreach ($key in @('state', 'gameData', 'mitmConf', 'snapshot', 'luaDir', 'ldplayerDir')) {
        if ($config[$key]) { $config[$key] = Resolve-LocalPath $config[$key] }
    }
    foreach ($key in @('snapshot', 'state')) {
        if ($local.Contains($key) -and
            (-not $config[$key] -or -not (Test-Path -LiteralPath $config[$key] -PathType Leaf))) {
            throw "${key}: 指定されたファイルが見つかりません: $($config[$key])"
        }
    }
    if (Test-Path -LiteralPath $config.state -PathType Container) {
        throw "state にファイルのパスを指定してください: $($config.state)"
    }
    foreach ($key in @('port', 'adminPort', 'proxyPort')) {
        $number = 0
        if (-not [int]::TryParse([string]$config[$key], [ref]$number) -or $number -lt 1 -or $number -gt 65535) {
            throw "${key}: 1～65535 のポート番号を指定してください。"
        }
        $config[$key] = $number
    }
    $advertise = $null
    if ($config.advertise -notmatch '^(?:[0-9]{1,3}\.){3}[0-9]{1,3}:[0-9]{1,5}$' -or
        -not [Net.IPEndPoint]::TryParse([string]$config.advertise, [ref]$advertise) -or
        $advertise.Address.Equals([Net.IPAddress]::Any) -or $advertise.Port -eq 0) {
        throw 'advertise に IPv4:ポート を指定してください。'
    }
    $gateway = Join-Path $work 'gateway-jp.json'
    if ($Offline -and -not (Test-Path -LiteralPath $gateway -PathType Leaf)) {
        throw "-Offline に必要なファイルが見つかりません: $gateway"
    }

    if (-not $NoUpdate) { $null = Find-Tool 'git.exe' }
    if (-not $NoBuild) { $cargo = Find-Tool 'cargo.exe' }
    $mitmdump = Find-Tool 'mitmdump.exe'
    if (-not $NoEmulator) {
        $ldDir = $config.ldplayerDir
        if (-not $ldDir) {
            $ldDir = Get-ChildItem -Path 'C:\LDPlayer\LDPlayer*' -Directory -ErrorAction SilentlyContinue |
                Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'ldconsole.exe') -PathType Leaf } |
                Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty FullName
        }
        if (-not $ldDir) { throw 'LDPlayer が見つかりません。ldplayerDir を指定してください。' }
        $console = Join-Path $ldDir 'ldconsole.exe'
        $adb = Join-Path $ldDir 'adb.exe'
        foreach ($tool in @($console, $adb)) {
            if (-not (Test-Path -LiteralPath $tool -PathType Leaf)) { throw "見つかりません: $tool" }
        }
    }

    foreach ($dir in @($work, (Split-Path -Parent $config.state), $config.mitmConf)) {
        $null = New-Item -ItemType Directory -Path $dir -Force
    }
    $env:CARGO_TARGET_DIR = Join-Path $work 'target'
    $serverExe = Join-Path $env:CARGO_TARGET_DIR 'release/shokaku.exe'
    if (-not $NoBuild) {
        Push-Location -LiteralPath $root
        try {
            & $cargo build --release -p shokaku --bin shokaku
            if ($LASTEXITCODE -ne 0) { throw "ビルドに失敗しました (終了コード $LASTEXITCODE)。" }
        } finally {
            Pop-Location
        }
    }
    if (-not (Test-Path -LiteralPath $serverExe -PathType Leaf)) { throw "見つかりません: $serverExe" }

    foreach ($name in @('SHOKAKU_LOCAL_ACCOUNT', 'SHOKAKU_LOCAL_PASSWORD_HASH', 'SHOKAKU_LOCAL_ACCOUNT_ID',
            'SHOKAKU_LOCAL_REGISTER_ID', 'SHOKAKU_GRANT', 'SHOKAKU_LOGIN_SNAPSHOT', 'SHOKAKU_LUA',
            'SHOKAKU_GATEWAY_SNAPSHOT', 'SHOKAKU_GATEWAY_LIVE_CLOCK', 'SHOKAKU_GATEWAY_RELAY',
            'SHOKAKU_GATEWAY_RELAY_ADVERTISE')) {
        Remove-Item -LiteralPath "Env:\$name" -ErrorAction SilentlyContinue
    }
    $env:SHOKAKU_GAMEDATA = $config.gameData
    if ($config.luaDir) { $env:SHOKAKU_LUA = $config.luaDir }
    if ($config.snapshot) { $env:SHOKAKU_LOGIN_SNAPSHOT = $config.snapshot }
    if ($NoUpdate) { $env:SHOKAKU_DATA_UPDATE = '0' }
    $env:SHOKAKU_SDK_ACCOUNT = "yostarjp:$($config.sdkUid):$($config.commanderId)"
    $env:SHOKAKU_SDK_UID = [string]$config.sdkUid
    $env:SHOKAKU_PLAYER_STATE = $config.state
    $env:SHOKAKU_ADVERTISE = $config.advertise
    $env:SHOKAKU_ADMIN_API = "127.0.0.1:$($config.adminPort)"
    if ($FrameLog) {
        $env:SHOKAKU_FRAME_LOG = Join-Path $work 'frames.log'
    } else {
        Remove-Item -LiteralPath 'Env:\SHOKAKU_FRAME_LOG' -ErrorAction SilentlyContinue
    }
    $env:SHOKAKU_PACKET_TRACE = '1'
    $env:PYTHONDONTWRITEBYTECODE = '1'
    if ($Offline) {
        $env:SHOKAKU_GATEWAY_SNAPSHOT = $gateway
        $env:SHOKAKU_GATEWAY_LIVE_CLOCK = '1'
    } else {
        $env:SHOKAKU_GATEWAY_RELAY = 'blhxjploginapi.azurlane.jp:80'
        $env:SHOKAKU_GATEWAY_RELAY_ADVERTISE = $config.advertise
    }

    $server = Start-Background $serverExe @("127.0.0.1:$($config.port)", 'JP') 'server'
    $children += $server
    $started += @{ id = $server.Id; name = $server.ProcessName; started = [string]$server.StartTime.ToUniversalTime().Ticks }
    $ownsPidFile = $true
    ConvertTo-Json -InputObject $started | Set-Content -LiteralPath $pidFile -Encoding utf8
    $serverLog = Join-Path $work 'server.err.log'
    try {
        Wait-Until $server {
            (Select-String -LiteralPath $serverLog -Pattern "listening on 127.0.0.1:$($config.port)" -SimpleMatch -Quiet) -and
                (Test-Listener $config.port)
        } 900 "サーバーが起動しませんでした。ログ: $serverLog"
    } finally {
        Show-DataUpdate $serverLog
    }

    if (Test-Listener $config.proxyPort) { throw "proxyPort $($config.proxyPort) は使用中です。" }
    $ca = Join-Path $config.mitmConf 'mitmproxy-ca-cert.pem'
    $addon = Join-Path $root 'tools/mitm/sdk_mock.py'
    $proxy = Start-Background $mitmdump @('--listen-host', '127.0.0.1', '--listen-port', $config.proxyPort,
        '--set', "confdir=$($config.mitmConf)", '--set', 'ssl_insecure=true', '-s', $addon,
        '--ignore-hosts', '^blhxstatic\.yo-star\.com', '--ignore-hosts', '^.*\.googleapis\.com',
        '--ignore-hosts', '^.*\.ldmnq\.com', '--set', 'flow_detail=0') 'mitm'
    $children += $proxy
    $started += @{ id = $proxy.Id; name = $proxy.ProcessName; started = [string]$proxy.StartTime.ToUniversalTime().Ticks }
    ConvertTo-Json -InputObject $started | Set-Content -LiteralPath $pidFile -Encoding utf8
    Wait-Until $proxy {
        (Test-Path -LiteralPath $ca -PathType Leaf) -and (Test-Listener $config.proxyPort)
    } 60 "mitmproxy が起動しませんでした。ログ: $(Join-Path $work 'mitm.err.log')"

    if (-not $NoEmulator) {
        $running = & $console isrunning --index 0
        if ($LASTEXITCODE -ne 0 -or ($running -join '').Trim() -ne 'running') {
            & $console launch --index 0 | Out-Null
            if ($LASTEXITCODE -ne 0) { throw 'LDPlayer の起動に失敗しました。' }
        }
        Wait-Until $server {
            (Invoke-Adb -Arguments @('shell', 'getprop', 'sys.boot_completed') -Probe) -eq '1'
        } 300 'LDPlayer の起動を確認できませんでした。'
        $hash = Get-CertificateHash $ca
        $null = Invoke-Adb -Arguments @('push', $ca, "/sdcard/$hash.0")
        $null = Invoke-Adb -Arguments @('push', (Join-Path $PSScriptRoot 'ca.sh'), '/data/local/tmp/ca.sh')
        $null = Invoke-Adb -Arguments @('shell', "su -c 'sh /data/local/tmp/ca.sh $hash'")
        $ip = $advertise.Address.ToString()
        ConvertTo-Json -InputObject @{ adb = $adb; serial = $config.adbSerial } |
            Set-Content -LiteralPath $emulatorFile -Encoding utf8
        $null = Invoke-Adb -Arguments @('shell', 'settings', 'put', 'global', 'http_proxy', "${ip}:$($config.proxyPort)")
        $subnet = $ip -replace '\.[0-9]+$', '.0/24'
        $null = Invoke-Adb -Arguments @('shell', "su -c 'iptables -t nat -F OUTPUT; iptables -t nat -A OUTPUT -p tcp --dport 80 ! -d $subnet -j DNAT --to-destination $advertise'")
    }
    Write-Host "翔鶴を起動しました。ログ: $work"
} catch {
    foreach ($child in $children) {
        if (-not $child.HasExited) {
            Stop-Process -InputObject $child -ErrorAction SilentlyContinue
            $null = $child.WaitForExit(5000)
        }
    }
    if ($ownsPidFile) {
        Remove-Item -LiteralPath $pidFile -ErrorAction SilentlyContinue
    }
    Write-Error $_ -ErrorAction Continue
    exit 1
}
