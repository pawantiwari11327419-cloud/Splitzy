param(
  [Parameter(Mandatory = $true)]
  [string]$SourceAccount,
  [ValidateSet('testnet', 'mainnet')]
  [string]$Network = 'testnet'
)

$repoRoot = Split-Path -Parent $PSScriptRoot
$billManifest = Join-Path $repoRoot 'soroban\Cargo.toml'
$billWasm = Join-Path $repoRoot 'soroban\target\wasm32v1-none\release\split_bill_contract.wasm'
$registryManifest = Join-Path $repoRoot 'soroban\receipt-registry\Cargo.toml'
$registryWasm = Join-Path $repoRoot 'soroban\receipt-registry\target\wasm32v1-none\release\splitzy_receipt_registry.wasm'

cargo build --manifest-path $billManifest --target wasm32v1-none --release
if ($LASTEXITCODE -ne 0) { throw 'Split bill contract build failed.' }

cargo build --manifest-path $registryManifest --target wasm32v1-none --release
if ($LASTEXITCODE -ne 0) { throw 'Receipt registry contract build failed.' }

$receiptRegistryId = stellar contract deploy --wasm $registryWasm --source-account $SourceAccount --network $Network
if ($LASTEXITCODE -ne 0) { throw 'Receipt registry deployment failed.' }

$splitBillId = stellar contract deploy --wasm $billWasm --source-account $SourceAccount --network $Network
if ($LASTEXITCODE -ne 0) { throw 'Split bill contract deployment failed.' }

Write-Host ''
Write-Host 'Splitzy contracts deployed successfully.'
Write-Host "NEXT_PUBLIC_SPLIT_BILL_CONTRACT_ID=$splitBillId"
Write-Host "NEXT_PUBLIC_RECEIPT_REGISTRY_CONTRACT_ID=$receiptRegistryId"
