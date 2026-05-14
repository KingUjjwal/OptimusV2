Start-Process -FilePath "node" -ArgumentList "node_modules\vite\bin\vite.js","--port","5173" -WorkingDirectory "C:\coding\Rust\OptimusV2\frontend" -PassThru -NoNewWindow -RedirectStandardOutput "$env:TEMP\vite-stdout.txt" -RedirectStandardError "$env:TEMP\vite-stderr.txt"
Start-Sleep 5
Write-Host "=== STDOUT ==="
Get-Content "$env:TEMP\vite-stdout.txt"
Write-Host "=== STDERR ==="
Get-Content "$env:TEMP\vite-stderr.txt"
