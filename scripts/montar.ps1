<#
.SYNOPSIS
  Monta ou atualiza a Pandora num pendrive ou numa pasta. Não formata nem mexe nos
  seus arquivos: só substitui os da própria Pandora. Modelos e conversas ficam.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\montar.ps1 -Destino E:\ -BaixarModelo
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\montar.ps1 -Destino E:\ -Modelo C:\modelos\outro.gguf
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\montar.ps1 -Destino E:\
  Atualiza só o programa e o motor.
#>
param(
  [Parameter(Mandatory)] [string] $Destino,
  [string] $Modelo,
  [switch] $BaixarModelo,
  [string] $Exe
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = 'Tls12'

# Como no programa: português no Windows em português, inglês nos outros.
$portugues = (Get-UICulture).TwoLetterISOLanguageName -eq 'pt'
function Get-Frase($Pt, $En) { if ($portugues) { $Pt } else { $En } }

# Ao trocar a versão, refaça também licencas\motor-bibliotecas.txt e motor-interface.txt.
$versao = 'b13688'
$motor = @{
  Url  = "https://github.com/ggml-org/llama.cpp/releases/download/$versao/llama-$versao-bin-win-vulkan-x64.zip"
  Hash = '55f5444c6f44865b81926c06ddb05e0b16516a7bbb5693bf301730875ef2faf3'
}
# O 4B é o padrão; o 2B atende PCs sem placa de vídeo ou com pouca memória.
$padrao = @(
  @{
    Url     = 'https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf'
    Hash    = '00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4'
    Tamanho = 2740937888
  }
  @{
    Url     = 'https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf'
    Hash    = 'aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223'
    Tamanho = 1280835840
  }
)
# Só o que o chat usa. Ficam de fora o llama-connect e o RPC, de acesso remoto.
$usados = 'llama-server.exe', 'llama-server-impl.dll', 'llama-common.dll', 'llama.dll', 'mtmd.dll',
  'ggml.dll', 'ggml-base.dll', 'ggml-vulkan.dll', 'ggml-cpu-*.dll', 'libomp.dll', 'LICENSE*'

# Programas que escrevem o andamento no canal de erro. No PowerShell 5.1, com a
# saída redirecionada, isso interromperia o script; vale o código de saída.
function Invoke-Programa([scriptblock] $Comando) {
  $ErrorActionPreference = 'Continue'
  & $Comando
}

function Save-Conferido($Url, $Hash, $Arquivo, $Tamanho) {
  if ((Test-Path -LiteralPath $Arquivo) -and (Get-FileHash -LiteralPath $Arquivo -Algorithm SHA256).Hash -eq $Hash) {
    $nome = Split-Path $Arquivo -Leaf
    Write-Host (Get-Frase "$nome já está no destino" "$nome is already at the destination")
    return
  }
  $quanto = if ($Tamanho) { (Get-Frase ' ({0:n1} GB, pode demorar)' ' ({0:n1} GB, this may take a while)') -f ($Tamanho / 1e9) }
  Write-Host "$(Get-Frase 'Baixando' 'Downloading') $(Split-Path $Url -Leaf)$quanto"
  # Só ganha o nome final depois de conferido, para nunca sobrar um arquivo cortado.
  $parcial = "$Arquivo.parcial"
  try {
    Invoke-Programa { curl.exe -fL --retry 5 --retry-all-errors -sS -o $parcial $Url }
    if ($LASTEXITCODE) { throw (Get-Frase "Falha ao baixar $Url" "Failed to download $Url") }
    if ((Get-FileHash -LiteralPath $parcial -Algorithm SHA256).Hash -ne $Hash) { throw (Get-Frase "O arquivo baixado não confere com o esperado: $Url" "The downloaded file does not match the expected one: $Url") }
    Move-Item -LiteralPath $parcial $Arquivo -Force
  } finally { if (Test-Path -LiteralPath $parcial) { Remove-Item -LiteralPath $parcial } }
}

$raiz = Split-Path $PSScriptRoot
if (-not $Exe -and -not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  throw (Get-Frase 'Não encontrei o Rust. Instale por https://rustup.rs e abra um terminal novo.' 'Rust not found. Install it from https://rustup.rs and open a new terminal.')
}
if (-not (Test-Path -LiteralPath $Destino)) { New-Item -ItemType Directory $Destino | Out-Null }
$Destino = (Resolve-Path -LiteralPath $Destino).ProviderPath
if ($Destino.TrimEnd('\') -eq $raiz) { throw (Get-Frase 'O destino não pode ser a pasta do projeto. Use uma subpasta, por exemplo dist.' 'The destination cannot be the project folder. Use a subfolder, for example dist.') }
if (Get-Process Pandora, llama-server -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($Destino.TrimEnd('\') + '\', 'OrdinalIgnoreCase') }) {
  throw (Get-Frase 'A Pandora está aberta nesse destino. Clique em Encerrar e rode o script de novo.' 'Pandora is open at that destination. Click Quit and run the script again.')
}
# Sobras de uma cópia ou de um download interrompidos; só dos arquivos desta vez.
function Clear-Parcial($Nome) {
  $sobra = Join-Path $Destino "modelos\$Nome.parcial"
  if (Test-Path -LiteralPath $sobra) { Remove-Item -LiteralPath $sobra }
}
$volume = Get-Volume -FilePath $Destino

$arquivos = @()
$tamanhos = @()
if ($Modelo) {
  $arquivos = @(Get-Item -LiteralPath $Modelo)
  if ($arquivos[0].PSIsContainer) { throw (Get-Frase 'Em -Modelo, indique o arquivo .gguf, não a pasta.' 'In -Modelo, give the .gguf file, not the folder.') }
  # De um modelo dividido, leva todas as partes.
  if ($arquivos[0].Name -match '^(.+)-\d{5}-of-(\d{5})\.gguf$') {
    $partes = '^' + [regex]::Escape($Matches[1]) + '-\d{5}-of-' + $Matches[2] + '\.gguf$'
    $total = [int]$Matches[2]
    $arquivos = @(Get-ChildItem -LiteralPath $arquivos[0].DirectoryName -File | Where-Object { $_.Name -match $partes })
    if ($arquivos.Count -ne $total) { throw (Get-Frase "O modelo tem $total partes, mas só achei $($arquivos.Count)." "Found only $($arquivos.Count) of the model's $total parts.") }
  }
  # Já copiado: mesmo tamanho e data. Uma cópia cortada fica com outra data.
  $arquivos = @($arquivos | Where-Object {
    $ja = Get-Item -LiteralPath (Join-Path $Destino "modelos\$($_.Name)") -ErrorAction SilentlyContinue
    -not $ja -or $ja.Length -ne $_.Length -or [Math]::Abs(($ja.LastWriteTimeUtc - $_.LastWriteTimeUtc).TotalSeconds) -gt 2
  })
  $tamanhos = @($arquivos | ForEach-Object { Clear-Parcial $_.Name; $_.Length })
} elseif ($BaixarModelo) {
  $tamanhos = @($padrao | Where-Object {
    Clear-Parcial (Split-Path $_.Url -Leaf)
    $ja = Get-Item -LiteralPath (Join-Path $Destino "modelos\$(Split-Path $_.Url -Leaf)") -ErrorAction SilentlyContinue
    -not $ja -or $ja.Length -ne $_.Tamanho
  } | ForEach-Object { $_.Tamanho })
}
$bytes = ($tamanhos | Measure-Object -Sum).Sum
if ($volume.FileSystem -eq 'FAT32' -and ($tamanhos | Measure-Object -Maximum).Maximum -ge 4GB) {
  throw (Get-Frase 'O destino está em FAT32, que não aceita arquivos de 4 GB ou mais. Use exFAT ou um modelo menor.' 'The destination is formatted as FAT32, which does not accept files of 4 GB or more. Use exFAT or a smaller model.')
}
if ((Get-Volume -FilePath $Destino).SizeRemaining -lt $bytes + 100MB) { throw (Get-Frase 'Não há espaço livre suficiente no destino.' 'There is not enough free space at the destination.') }

if (-not $Exe) {
  Push-Location $raiz
  $codificacao = [Console]::OutputEncoding
  # Sem isto, o programa levaria dentro dele o nome de usuário de quem o compilou.
  $ajuste = Join-Path ([IO.Path]::GetTempPath()) ('pandora-' + [guid]::NewGuid().ToString('N') + '.toml')
  $troca = ConvertTo-Json "--remap-path-prefix=$env:USERPROFILE=~"
  try {
    [IO.File]::WriteAllText($ajuste, "[target.x86_64-pc-windows-msvc]`nrustflags = [$troca]`n")
    [Console]::OutputEncoding = [Text.Encoding]::UTF8 # o cargo escreve caminhos com acento em UTF-8
    # O caminho do executável vem do próprio cargo, que respeita CARGO_TARGET_DIR.
    $saida = Invoke-Programa { cargo build --release --config $ajuste --message-format=json-render-diagnostics }
    if ($LASTEXITCODE) { throw (Get-Frase 'A compilação falhou. Confira se as ferramentas de C++ do Visual Studio estão instaladas.' 'The build failed. Check that the Visual Studio C++ tools are installed.') }
    $Exe = ($saida | ConvertFrom-Json | Where-Object executable | Select-Object -Last 1).executable
  } finally {
    [Console]::OutputEncoding = $codificacao
    Remove-Item -LiteralPath $ajuste -ErrorAction SilentlyContinue
    Pop-Location
  }
}

$pastaMotor = Join-Path $Destino 'runtime\vulkan'
$pastaModelos = Join-Path $Destino 'modelos'
$licencas = Join-Path $Destino 'licencas'
New-Item -ItemType Directory -Force $pastaMotor, $pastaModelos, $licencas | Out-Null

$tmp = Join-Path ([IO.Path]::GetTempPath()) ('pandora-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $tmp | Out-Null
try {
  Save-Conferido $motor.Url $motor.Hash "$tmp\motor.zip"
  Expand-Archive "$tmp\motor.zip" "$tmp\motor"
  foreach ($nome in $usados) { Copy-Item "$tmp\motor\$nome" $pastaMotor -Force }
} finally { Remove-Item $tmp -Recurse -Force }

# O motor precisa do Visual C++, que um PC recém-instalado pode não ter.
$vc = Get-ChildItem "$env:ProgramFiles\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT",
  "${env:ProgramFiles(x86)}\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'msvcp140.dll') } |
  Sort-Object { (Get-Item (Join-Path $_.FullName 'msvcp140.dll')).VersionInfo.FileVersionRaw } | Select-Object -Last 1
if ($vc) {
  # Com uma versão anterior a esta, o motor fecha assim que abre.
  $v = (Get-Item (Join-Path $vc.FullName 'msvcp140.dll')).VersionInfo.FileVersionRaw
  if ($v -lt [version]'14.40') { throw (Get-Frase "O Visual C++ encontrado é o $v e o motor precisa do 14.40 ou mais novo. Atualize o Visual Studio." "Found Visual C++ $v, but the engine needs 14.40 or newer. Update Visual Studio.") }
  foreach ($d in 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll') { Copy-Item (Join-Path $vc.FullName $d) $pastaMotor -Force }
} else {
  Write-Warning (Get-Frase 'Não achei as DLLs do Visual C++. A Pandora só vai abrir em PCs que já as tenham.' 'Visual C++ DLLs not found. Pandora will only open on PCs that already have them.')
}

Copy-Item $Exe (Join-Path $Destino 'Pandora.exe') -Force
@(Get-Content -LiteralPath (Join-Path $raiz 'NOTICE') -Encoding UTF8; ''; Get-Content -LiteralPath (Join-Path $raiz 'LICENSE') -Encoding UTF8) | Set-Content -LiteralPath (Join-Path $licencas 'pandora.txt') -Encoding UTF8
Copy-Item -LiteralPath (Join-Path $raiz 'ui\fonts\OFL.txt') (Join-Path $licencas 'fontes-ibm-plex.txt') -Force
Get-ChildItem -LiteralPath (Join-Path $raiz 'licencas') -File | Copy-Item -Destination $licencas -Force

# O Bloco de Notas de Windows antigos só reconhece os acentos com a marca UTF-8.
foreach ($nome in 'LEIA-ME', 'READ-ME') {
  $texto = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "$nome.txt"))
  $final = Join-Path $Destino "$nome.txt"
  if ((Test-Path -LiteralPath $final) -and @([IO.File]::ReadAllLines($final))[0] -ne 'PANDORA') {
    $final = Join-Path $Destino "$nome Pandora.txt" # o outro é da pessoa
  }
  [IO.File]::WriteAllText($final, ($texto -replace '\r?\n', "`r`n"), (New-Object Text.UTF8Encoding $true))
}

# Nome e ícone da unidade no Explorador. Não abre nada: o Windows não permite isso em pendrives.
$autorun = Join-Path $Destino 'autorun.inf'
if ($Destino -eq [IO.Path]::GetPathRoot($Destino) -and -not (Test-Path -LiteralPath $autorun)) {
  [IO.File]::WriteAllText($autorun, "[autorun]`r`nlabel=Pandora`r`nicon=Pandora.exe,0`r`n")
}

foreach ($a in $arquivos) {
  Write-Host "$(Get-Frase 'Copiando' 'Copying') $($a.Name)"
  $final = Join-Path $pastaModelos $a.Name
  try {
    Copy-Item -LiteralPath $a.FullName "$final.parcial" -Force
    Move-Item -LiteralPath "$final.parcial" $final -Force
  } finally { if (Test-Path -LiteralPath "$final.parcial") { Remove-Item -LiteralPath "$final.parcial" } }
}
if ($BaixarModelo -and -not $Modelo) {
  foreach ($p in $padrao) { Save-Conferido $p.Url $p.Hash (Join-Path $pastaModelos (Split-Path $p.Url -Leaf)) $p.Tamanho }
}
Write-Host "$(Get-Frase 'Pronto. Abra' 'Done. Open') $(Join-Path $Destino 'Pandora.exe')"
