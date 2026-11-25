param(
    [Parameter(Mandatory=$true)][string]$Config,
    [string]$Image = 'shokaku-amagi-oracle:go-postgres',
    [string]$Name = 'shokaku-diff-oracle',
    [int]$HostPort = 18081,
    [int]$ContainerPort = 80
)
$ConfigPath = (Resolve-Path $Config).Path
docker image inspect $Image --format '{{json .Config}}'
docker run --name $Name --rm -p "${HostPort}:${ContainerPort}" --mount "type=bind,source=${ConfigPath},target=/app/server.local.toml,readonly" $Image
