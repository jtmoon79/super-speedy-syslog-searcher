#!/usr/bin/env pwsh
#
# Run mdtohtml with preferred options.
#
#     go install github.com/gomarkdown/mdtohtml@latest
#
# Same as `mdtohtml.sh`.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [ValidateNotNullOrEmpty()]
    [string] $File,

    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]] $MdtohtmlArguments
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3.0

$File = (Resolve-Path -LiteralPath $File).Path
$fileHtml = "${File}.html"

$mdtohtmlCommand = Get-Command mdtohtml -CommandType Application -ErrorAction SilentlyContinue |
    Select-Object -First 1

if (-not $mdtohtmlCommand) {
    $goBinDirectories = [System.Collections.Generic.List[string]]::new()
    if ($env:GOPATH) {
        foreach ($goPath in ($env:GOPATH -split [System.IO.Path]::PathSeparator)) {
            if ($goPath) {
                $goBinDirectories.Add((Join-Path $goPath 'bin'))
            }
        }
    }
    if ($env:USERPROFILE) {
        $goBinDirectories.Add((Join-Path $env:USERPROFILE 'go\bin'))
    }

    foreach ($goBinDirectory in $goBinDirectories) {
        $candidate = Join-Path $goBinDirectory 'mdtohtml.exe'
        if (Test-Path -LiteralPath $candidate) {
            $mdtohtmlCommand = Get-Item -LiteralPath $candidate
            break
        }
    }
}

if (-not $mdtohtmlCommand) {
    [Console]::Error.WriteLine('ERROR: mdtohtml is not installed.')
    [Console]::Error.WriteLine("       go install 'github.com/gomarkdown/mdtohtml@latest'")
    exit 1
}

$cssSnippet = @'
table {  border-collapse: collapse; width: 100%;}

th,
td {
  border: 1px solid #666;
  padding: 0.5rem 0.75rem;
  text-align: left;
}

th {
  background: #e9ecef;
  font-weight: 700;
  border-bottom: 2px solid #333;
}
'@

$jsSnippet = @'
document.addEventListener('DOMContentLoaded', function () {
  var columnTypes = ['alpha', 'numeric', 'alpha', 'numeric', 'numeric', 'numeric'];

  function numericValue(text) {
    var match = String(text).replace(/,/g, '').match(/-?[0-9]+(?:[.][0-9]+)?/);
    return match ? Number(match[0]) : NaN;
  }

  function compareCells(aText, bText, type, asc) {
    if (type === 'numeric') {
      var aNum = numericValue(aText);
      var bNum = numericValue(bText);
      var aNaN = Number.isNaN(aNum);
      var bNaN = Number.isNaN(bNum);

      if (aNaN && bNaN) {
        return 0;
      }
      if (aNaN) {
        return 1;
      }
      if (bNaN) {
        return -1;
      }
      return asc ? aNum - bNum : bNum - aNum;
    }

    var cmp = String(aText).localeCompare(String(bText), undefined, {
      numeric: true,
      sensitivity: 'base'
    });
    return asc ? cmp : -cmp;
  }

  function getRowsForSort(table) {
    if (table.tBodies && table.tBodies.length > 0) {
      return {
        container: table.tBodies[0],
        rows: Array.from(table.tBodies[0].rows)
      };
    }

    var allRows = Array.from(table.rows);
    return {
      container: table,
      rows: allRows.slice(1)
    };
  }

  Array.from(document.querySelectorAll('table')).forEach(function (table) {
    var headerRow = table.tHead && table.tHead.rows.length > 0
      ? table.tHead.rows[0]
      : table.rows[0];

    if (!headerRow) {
      return;
    }

    Array.from(headerRow.cells).forEach(function (th, colIndex) {
      th.style.cursor = 'pointer';
      th.addEventListener('click', function () {
        var rowsInfo = getRowsForSort(table);
        var rows = rowsInfo.rows;
        var sortType = columnTypes[colIndex] || 'alpha';
        var currentlyAsc = th.getAttribute('data-sort-dir') === 'asc';
        var asc = !currentlyAsc;

        Array.from(headerRow.cells).forEach(function (cell) {
          if (cell !== th) {
            cell.removeAttribute('data-sort-dir');
          }
        });

        rows.sort(function (aRow, bRow) {
          var aCell = aRow.cells[colIndex];
          var bCell = bRow.cells[colIndex];
          var aText = aCell ? aCell.textContent.trim() : '';
          var bText = bCell ? bCell.textContent.trim() : '';
          return compareCells(aText, bText, sortType, asc);
        });

        rows.forEach(function (row) {
          rowsInfo.container.appendChild(row);
        });

        th.setAttribute('data-sort-dir', asc ? 'asc' : 'desc');
      });
    });
  });
});
'@

$allArguments = @('-page', $File) + $MdtohtmlArguments
$diagnosticArguments = @($allArguments | ForEach-Object {
        if ($_ -match '\s') { "'$_'" } else { $_ }
    })
[Console]::Error.WriteLine("mdtohtml $($diagnosticArguments -join ' ')")

$mdtohtmlPath = $null
if ($mdtohtmlCommand.PSObject.Properties.Name -contains 'Source') {
    $mdtohtmlPath = $mdtohtmlCommand.Source
}
elseif ($mdtohtmlCommand.PSObject.Properties.Name -contains 'Path') {
    $mdtohtmlPath = $mdtohtmlCommand.Path
}
elseif ($mdtohtmlCommand.PSObject.Properties.Name -contains 'FullName') {
    $mdtohtmlPath = $mdtohtmlCommand.FullName
}
if (-not $mdtohtmlPath) {
    throw 'Could not determine the mdtohtml executable path.'
}
$htmlLines = @(& $mdtohtmlPath -page $File @MdtohtmlArguments)
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$style = "<style>`n${cssSnippet}`n</style>"
$script = "<script>`n${jsSnippet}`n</script>"
$injected = "${style}`n${script}"
$inserted = $false
$outputLines = [System.Collections.Generic.List[string]]::new()

foreach ($line in $htmlLines) {
    if (-not $inserted -and $line -match '(?i)</head\s*>') {
        $outputLines.Add($injected)
        $inserted = $true
    }
    $outputLines.Add([string] $line)
}

if (-not $inserted) {
    $outputLines.Add($injected)
}

$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllLines($fileHtml, $outputLines, $utf8NoBom)
