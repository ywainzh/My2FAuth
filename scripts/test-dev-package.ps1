param(
  [string]$ExecutablePath = (Join-Path (Split-Path -Parent $PSScriptRoot) 'src-tauri\target\debug\my2fauth.exe'),
  [int]$TimeoutSeconds = 10
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $ExecutablePath)) {
  throw "Debug executable not found: $ExecutablePath"
}

$listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 1420)
$process = $null
$client = $null

try {
  try {
    $listener.Start()
  } catch {
    throw 'Port 1420 is already in use. Stop the Vite dev server before running the smoke test.'
  }

  $acceptTask = $listener.AcceptTcpClientAsync()
  $process = Start-Process -FilePath $ExecutablePath -PassThru
  $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
  $windowReady = $false

  while ([DateTime]::UtcNow -lt $deadline) {
    if ($acceptTask.IsCompleted) {
      $client = $acceptTask.GetAwaiter().GetResult()
      throw 'Debug executable attempted to load the Vite dev URL at 127.0.0.1:1420.'
    }

    $process.Refresh()
    if ($process.HasExited) {
      throw "Debug executable exited during startup with code $($process.ExitCode)."
    }

    if ($process.MainWindowHandle -ne 0 -and $process.Responding) {
      $windowReady = $true
      break
    }

    Start-Sleep -Milliseconds 100
  }

  if (-not $windowReady) {
    throw "Debug executable did not create a responsive window within $TimeoutSeconds seconds."
  }

  $guardDeadline = [DateTime]::UtcNow.AddSeconds(2)
  while ([DateTime]::UtcNow -lt $guardDeadline) {
    if ($acceptTask.IsCompleted) {
      $client = $acceptTask.GetAwaiter().GetResult()
      throw 'Debug executable attempted to load the Vite dev URL at 127.0.0.1:1420.'
    }

    $process.Refresh()
    if ($process.HasExited -or -not $process.Responding) {
      throw 'Debug executable stopped responding during the startup smoke test.'
    }

    Start-Sleep -Milliseconds 100
  }

  [pscustomobject]@{
    Passed = $true
    ProcessId = $process.Id
    WindowTitle = $process.MainWindowTitle
    Responding = $process.Responding
    ConnectedToPort1420 = $false
  }
} finally {
  if ($client) {
    $client.Dispose()
  }

  $listener.Stop()

  if ($process -and -not $process.HasExited) {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
  }
}
