# Gets the files of others that an option of EngineHook needs, from their makers' own GitHub pages, into <To>. The same files as
# GET-FILES.cmd brings, but each by its place in the archive, so that nothing else of it is downloaded:
#   nvidia  DLSS, frame generation, Ray Reconstruction, Reflex (Streamline SDK 2.14.16; 58 MB), into <To>, the folder "streamline"
#   xemfg   MFG Unlocker 1.8.2 with Intel XeSS 3.0.2 (20 MB), into <To>\mfg
#   sm86    DLSSG for SM86 0.4.3-bugfix2 (144 MB), into <To>\helper
#   amd     FSR (FidelityFX SDK 2.4.0). The release has them: this is for one that has lost them.
# None of them is part of EngineHook and most may not be: each person gets them from their maker, under its licence, which is
# saved beside them.
#
# These files are loaded into the game's process. So each gets its name only when all of it is there, it is the very file this
# build was tested with (SHA-256), and, for the driver's libraries of NVIDIA, its signature is valid.
#
# What it says, a line each, is read by the launcher (`launcher/downloads.rs`):
#   @file <number> <of how many> <bytes> <name>     this one begins
#   @at <bytes>                                     so much of it is here
#   @error <why>                                    it ends without
#
# From EngineHook Revamped 0.1.4 (Volteone and contributors, GPL-3.0-or-later), which has it from Darner's get-nvidia-sdks.ps1,
# get-amd-fsr.ps1 and get-intel-xess.ps1 (GPL-3.0-or-later). Here with the files this build uses.
param(
    [Parameter(Mandatory)][ValidateSet('nvidia', 'xemfg', 'sm86', 'amd')][string]$Maker,
    # The folder for them.
    [Parameter(Mandatory)][string]$To
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
# (The launcher reads UTF-8.)
try { [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false } catch { }
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$makers = @{
    nvidia = @{
        Signed = 'O="?NVIDIA Corporation'
        Parts = @(
            @{ Url = 'https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip'; Files = @(
                @('bin/x64/nvngx_dlss.dll', 'nvngx_dlss.dll', 'D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E'),
                @('bin/x64/nvngx_dlssd.dll', 'nvngx_dlssd.dll', 'B49435AE346F227FEAFE7BBE937D88277EA0EE7323975EC06488F377FDB46CEE'),
                @('bin/x64/nvngx_dlssg.dll', 'nvngx_dlssg.dll', '8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7'),
                @('bin/x64/sl.interposer.dll', 'sl.interposer.dll', 'B1D7395AEBD7B9722841D64DCF7433680020B6A8E421F851C16D5BA0C2182EDF'),
                @('bin/x64/sl.common.dll', 'sl.common.dll', '38EEA3B4209AFC455636EA372B5933D65FCC13BECEC6C84D101DCFC4D8648F75'),
                @('bin/x64/sl.dlss.dll', 'sl.dlss.dll', '18871EEA87C90345DA97D8109FAA81EA7D5840E8D99B51B55B0E46CFA177F84E'),
                @('bin/x64/sl.dlss_d.dll', 'sl.dlss_d.dll', '8DFF36FD063094EB1F659E8D4DCD52C7423859A9C4A3DF3796084C48412D60AC'),
                @('bin/x64/sl.dlss_g.dll', 'sl.dlss_g.dll', '3ED9538DF724993BEA8A050195A6A78B9C8C8A566D5B05ADE477AAB3C390E90F'),
                @('bin/x64/sl.reflex.dll', 'sl.reflex.dll', '443577E869352436FF7EC8F4D9C90418D3E95368436CE219261E0F4F07A38122'),
                @('bin/x64/sl.pcl.dll', 'sl.pcl.dll', '5698C38E722318681F215C9FE68E45B9BEDD51378ACC699D8EEE26E961E57770'),
                @('bin/x64/nvngx_dlss.license.txt', 'nvngx_dlss.license.txt', '3027F23CA5A46DD9CB8183FBD522983A86F64D7DAAC5982912BF9F214671F294'),
                @('bin/x64/nis.license.txt', 'nis.license.txt', 'F80ECFBCE8A84A5B4C1C59DC5A9F0EE9CF5A989C9FBA3A9486EE874F7595A454'),
                @('bin/x64/reflex.license.txt', 'reflex.license.txt', 'EBF83C07FB3B2939908C3795D887AFDE3161C89A28BA391724EFC784CE1BDABE'),
                @('license.txt', 'license.txt', '7B6F23E7D6F3AD6292F9308D2B42CDC3D82AE4E9B2ABB55F230279D83BEDD43D')
            ) }
        )
    }
    xemfg = @{
        Parts = @(
            @{ Url = 'https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.8.2/MFGUnlocker-v1.8.2.zip'; Files = @(
                , @('MFGUnlocker.dll', 'mfg\MFGUnlocker.dll', 'B61D7F8441A369B2B2C795B73ED4A17D2CA379ED26AB48F45BD31C50A442089A')
            ) },
            @{ Url = 'https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip'; Files = @(
                @('bin/libxess_fg.dll', 'mfg\RTXMFG-XeSS\libxess_fg.dll', 'EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27'),
                @('bin/libxell.dll', 'mfg\RTXMFG-XeSS\libxell.dll', 'D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7'),
                @('LICENSE.txt', 'mfg\RTXMFG-XeSS\LICENSE.txt', '784BE42C39A4A4D03CF85D88E15E59D75828FCA773CE45B8DBFFFBD7EAF208DF'),
                @('third-party-programs.txt', 'mfg\RTXMFG-XeSS\third-party-programs.txt', 'E8D8899DBFC4DE0E8CA25560BE9358E03C1405D7C956D20A1838C3C709B9B51C')
            ) }
        )
    }
    sm86 = @{
        # Its settings as this build was tested with them.
        Text = @('helper\dlssg_sm86.ini', '3624B70A2E507CA1DFF5C6777A01413E74CCE22D7DA838C24B61C3C28E653ACA', 'OyBETFNTRyBTTTg2IC0gQ29weSB2ZXJzaW9uLmRsbCwgdGhpcyBJTkksIGFuZCBkbHNzZ19zbTg2XCBiZXNpZGUgdGhlIGdhbWUgRVhFIChvbmUgcHJveHkgRExMIG9ubHk7IHNlZSBhbHRlcm5hdGl2ZXNcUkVBRE1FLm1kKS4KOyBSVFggMjAgKFNNNzUpIC8gUlRYIDMwIChTTTg2KSBhdXRvLWRldGVjdGVkLiBSZXN0YXJ0IGdhbWUgYWZ0ZXIgZWRpdGluZy4gSW52YWxpZCB2YWx1ZXMgZGlzYWJsZSB0aGF0IGZlYXR1cmUgKGNoZWNrIGxvZykuCjsg5bCGIHZlcnNpb24uZGxs44CB5pysIElOSSDkuI4gZGxzc2dfc204Nlwg5aSN5Yi25Yiw5ri45oiP5Li756iL5bqP5peB77yI5LuF5pS+5LiA5Liq5Luj55CGIERMTO+8ie+8m+S/ruaUueWQjumHjeWQr+eUn+aViO+8m+Whq+mUmeWAvOS8muWBnOeUqOWvueW6lOWKn+iDveOAggoKW0dlbmVyYWxdCjsgMSA9IEZyYW1lIEdlbmVyYXRpb24gb24sIDAgPSBvZmYgLyAxID0g5byA5ZCv5bin55Sf5oiQ77yMMCA9IOWFs+mXrQpFbmFibGVkPTEKCltGcmFtZUdlbmVyYXRpb25dCjsgRW5naW5lOiBETFNTIChOVklESUEsIGRlZmF1bHQpIHwgWGVTUyAoSW50ZWwgWGVTUy1GRywgMlgtNFggb25seSwgbm8gZmFsbGJhY2spCkVuZ2luZT1YZVNTCjsgR2VuZXJhdGVkIGZyYW1lcyBwZXIgcmVhbCBmcmFtZTogMT0yWCwgMj0zWCwgMz00WCAoZGVmYXVsdCksIDQ9NVgsIDU9NlggKERMU1Mgb25seTsgWGVTUyBtYXggMykKTWF4R2VuZXJhdGVkRnJhbWVzPTMKCltETFNTR10KOyBPbmx5IGZvciBFbmdpbmU9RExTUyAvIOS7hSBFbmdpbmU9RExTUyDnlJ/mlYgKOyAwPXN0b2NrLCAxPWJpdC1leGFjdCBhY2NlbCAoZGVmYXVsdCksIDI9dGllciAxICsgbG9zc3kgaW1hZ2Uga2VybmVscywgMz1tYXggbG9zc3kgc3BlZWQKT3B0aW1pemVkPTEKOyBRdWFsaXR5IChkZWZhdWx0LCBiaXQtZXhhY3QpIHwgUGVyZm9ybWFuY2UgKElOVDggMjo0IHNwYXJzZSArIHplcm8tY2FuZCBmYXN0IHBhdGgsIGxvd2VyIFZSQU0pCk1vZGU9UXVhbGl0eQo7IEE9ZGVmYXVsdCwgQj1VSSByZWNvbXBvc2l0aW9uLCBDPUZHIExpdGUgKGZhc3Rlciwgc2xpZ2h0bHkgbG93ZXIgSFVEL2VkZ2UgcXVhbGl0eSkKUHJlc2V0PUEKCltYZVNTRkddCjsgT25seSBmb3IgRW5naW5lPVhlU1MgLyDku4UgRW5naW5lPVhlU1Mg55Sf5pWICjsgUXVhbGl0eSAoZGVmYXVsdCwgYml0LWV4YWN0KSB8IFBlcmZvcm1hbmNlIChJTlQ4IDI6NCBzcGFyc2UgKyBoYWxmLXJlcyBmYXN0IHBhdGgsIGxvd2VyIFZSQU0pCk1vZGU9UXVhbGl0eQo7IE9wdGljYWwgZmxvdzogQ29hcnNlIHwgTWlkZGxlIChkZWZhdWx0KSB8IEZpbmUgfCBDb2Fyc2VBdDRLIChDb2Fyc2UgPj0gNEssIGVsc2UgTWlkZGxlKQpGbG93UmVzb2x1dGlvbj1Db2Fyc2UKOyBVSSBjb21wb3NpdGlvbjogQXV0by8wPW9mZiAoZGVmYXVsdCwgaW50ZXJwb2xhdGUgZnVsbCBmcmFtZSksIDE9c3RyaWN0IEhVRC1sZXNzICsgVUkgY29tcG9zaXRlClVzZUh1ZGxlc3M9QXV0bwoKW1N1cGVyUmVzb2x1dGlvbl0KOyBSVFggMzAgLyAyMCBvbmx5LiBPZmYgKGRlZmF1bHQpIHwgQXV0by1QRVJGIChQZXJmb3JtYW5jZSB0aWVyKSB8IEF1dG8tSU5UOCAoUHJlY2lzaW9uIHRpZXIpCjsgR2xvYmFsIHByZXNldCBvdmVycmlkZTogTS1QRVJGIC8gTC1QRVJGIChQZXJmb3JtYW5jZSkgfCBNLUlOVDggLyBMLUlOVDggKFByZWNpc2lvbikgfCBNLUZQMTYgLyBMLUZQMTYgKGJhc2VsaW5lKQo7IE9wdGlvbmFsIHBlci10aWVyIGtleXM6IFRpZXJETEFBIC8gVGllclF1YWxpdHkgLyBUaWVyQmFsYW5jZWQgLyBUaWVyUGVyZm9ybWFuY2UgLyBUaWVyVWx0cmFQZXJmb3JtYW5jZSAvIFRpZXJVbHRyYVF1YWxpdHkKTW9kZT1PZmYKCltSYXlSZWNvbnN0cnVjdGlvbl0KOyBSVFggMzAgLyAyMCBvbmx5IChkcml2ZXIgPj0gNTgwKS4gT2ZmIChkZWZhdWx0KSB8IFBlcmZvcm1hbmNlICgxMDAlIGRlbnNlIHplcm8tZmxpY2tlciBmYXN0IHBhdGgpIHwgTWl4ZWQgKFByZWNpc2lvbiBoaWdoLWZpZGVsaXR5KQpNb2RlPU9mZgoKOyAtLS0gQWR2YW5jZWQgLyBEaWFnbm9zdGljcyAocmFyZWx5IG5lZWRlZCkgLyDku6XkuIvkuLrpnZ7luLjnlKjkuI7or4rmlq3pobkgLS0tCgpbUnVudGltZV0KOyBCdW5kbGVkIChkZWZhdWx0LCBkbHNzZ19zbTg2XHJ1bnRpbWVcbnZuZ3hfZGxzc2cuZGxsKSB8IEV4dGVybmFsIHwgUGlubmVkIChhZHZhbmNlZCkKTW9kZT1CdW5kbGVkCgpbTG9nZ2luZ10KOyBMZXZlbDogMD1vZmYsIDE9ZXJyb3JzIChkZWZhdWx0KSwgMj1pbmZvLCAzPXRyYWNlIC0+IDxEaXJlY3Rvcnk+XGRsc3NnX3NtODYubG9nCkxldmVsPTEKRGlyZWN0b3J5PWRsc3NnX3NtODZcbG9ncwoKOyBNb3JlIGFkdmFuY2VkIC8gW0NvbXBhdGliaWxpdHldIC8gW0RlYnVnXSBrZXlzIChEZWJ1Z0h1ZCwgVG9nZ2xlT2ZmaWNpYWxLZXksIE1hcmtlclNjYWxlLCBDYXB0dXJlLCBDYXB0dXJlU1IsIEZyYW1lVGltaW5nLCBSb3V0ZXIsIGV0Yy4pOiBzZWUgZG9jc1xJTlNUQUxMLm1kCg==')
        Parts = @(
            @{ Url = 'https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix2/dlssg-release-0.4.3-bugfix2-x64.zip'; Files = @(
                @('version.dll', 'helper\version.dll', '898190FE1521027CD6B3A2A881A2558A993BE7DBF9C94EC90C6128E36F634A56'),
                @('LICENSE.md', 'helper\LICENSE.md', '7537220F50C6430D953EDA8BFF01F0817014E604CB3607F3B62C786D070D8570'),
                @('THIRD_PARTY_NOTICES.txt', 'helper\THIRD_PARTY_NOTICES.txt', '4963071AAD4988B4B2323A35EB36AE0FBB23FABA3D50BE03CF0D85313F5206B9'),
                @('dlssg_sm86/backend/sm86_backend.dll', 'helper\dlssg_sm86\backend\sm86_backend.dll', '2E73FF16DB16CF75BD9AECFDBE918520C112DB4595572602BAB0BE311E472FDB'),
                @('dlssg_sm86/kernels/fg_kernels.dll', 'helper\dlssg_sm86\kernels\fg_kernels.dll', '1B98A185873EDEFBFAC0FBC2874B1DA85289B84C963D340F87C7CC5E7EAFF7B3'),
                @('dlssg_sm86/rr/nvngx_dlssd.dll', 'helper\dlssg_sm86\rr\nvngx_dlssd.dll', '8BE37E0DA7A04852A84E45315F7D231CA59A3C3C71F6B4EA9680E883966B3CBF'),
                @('dlssg_sm86/rr/rr_kernels.dll', 'helper\dlssg_sm86\rr\rr_kernels.dll', '66450C1E516C8341323ADB95EB4B872B8165EE6BEC0EDC0C7919368C94D4CC7A'),
                @('dlssg_sm86/runtime/nvngx_dlssg.dll', 'helper\dlssg_sm86\runtime\nvngx_dlssg.dll', 'CADEE1AA6DB3907BABDC3285DA2AEBC4553D92B89C38BA3EAE8ABD8BBA1BEA72'),
                @('dlssg_sm86/sr/nvngx_dlss.dll', 'helper\dlssg_sm86\sr\nvngx_dlss.dll', '858CCFF96360C3098DB9264CD6F13D04A027E09B6CE7AD5BBC297570E824B4F2'),
                @('dlssg_sm86/sr/sr_kernels.dll', 'helper\dlssg_sm86\sr\sr_kernels.dll', 'DA77FB2EE39137145545511B68A179C85942B32615DDC615DCC4807A9C48801C'),
                @('dlssg_sm86/xefg/xefg_kernels.dll', 'helper\dlssg_sm86\xefg\xefg_kernels.dll', '00BF4D9A07BA9E855C9AF2CDF76037C55ED14AB42A19E7F78917413CA846E73F')
            ) }
        )
    }
    amd = @{
        Parts = @(
            # A folder of single files, not an archive.
            @{ Folder = 'https://raw.githubusercontent.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/v2.4.0/Kits/FidelityFX'; Files = @(
                @('signedbin/amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_loader_dx12.dll', 'E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB'),
                @('signedbin/amd_fidelityfx_upscaler_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll', 'AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE')
            ) }
        )
    }
}

function Say([string]$Line) { [Console]::Out.WriteLine($Line); [Console]::Out.Flush() }

function Ask([string]$Url) {
    $q = [Net.WebRequest]::Create($Url)
    if ($q -is [Net.HttpWebRequest]) {
        $q.UserAgent = 'get-files'
        # (Without a word from the server for so long, it is given up.)
        $q.Timeout = 30000
        $q.ReadWriteTimeout = 30000
    }
    $q
}

# What a server sends, into $Out; $Tell: it is a file whose progress shows.
function Copy-Answer($Answer, $Out, [bool]$Tell) {
    $in = $Answer.GetResponseStream()
    $piece = New-Object byte[] 262144
    [long]$here = 0
    [long]$told = 0
    while (($n = $in.Read($piece, 0, $piece.Length)) -gt 0) {
        $Out.Write($piece, 0, $n)
        $here += $n
        if ($Tell -and $here - $told -ge 524288) { Say "@at $here"; $told = $here }
    }
}

# Bytes first..last of a URL.
function Get-Range([string]$Url, [long]$First, [long]$Last, [bool]$Tell = $false) {
    $q = Ask $Url
    $q.AddRange($First, $Last)
    $r = $q.GetResponse()
    try {
        if ([int]$r.StatusCode -ne 206) { throw 'the server does not give parts of the file' }
        $m = New-Object IO.MemoryStream
        Copy-Answer $r $m $Tell
        if ($m.Length -ne $Last - $First + 1) { throw 'the connection ended early' }
        , $m.ToArray()
    } finally { $r.Close() }
}

# Where GitHub keeps a file (an address that holds for some minutes only), and its length.
function Find-Real([string]$Url) {
    $q = Ask $Url
    $q.Method = 'HEAD'
    $r = $q.GetResponse()
    $r.ResponseUri.AbsoluteUri
    $r.ContentLength
    $r.Close()
}

# The directory of a zip on a server, which is at its end: each file in it can then be asked for by its place, without the rest.
function Get-Directory([string]$Url) {
    $real, $length = Find-Real $Url
    $tailLen = [Math]::Min($length, 2MB)
    $tail = Get-Range $real ($length - $tailLen) ($length - 1)
    $end = -1
    for ($i = $tail.Length - 22; $i -ge 0; $i--) {
        if ($tail[$i] -eq 0x50 -and $tail[$i + 1] -eq 0x4b -and $tail[$i + 2] -eq 5 -and $tail[$i + 3] -eq 6) { $end = $i; break }
    }
    if ($end -lt 0) { throw 'no zip directory found' }
    $dirSize = [BitConverter]::ToUInt32($tail, $end + 12)
    $dirAt = [BitConverter]::ToUInt32($tail, $end + 16)
    [byte[]]$dir = if ($dirAt -ge $length - $tailLen) {
        $from = [int]($dirAt - ($length - $tailLen)); , $tail[$from..($from + $dirSize - 1)]
    } else { Get-Range $real $dirAt ($dirAt + $dirSize - 1) }
    $found = @{}
    $at = 0
    while ($at + 46 -le $dir.Length -and [BitConverter]::ToUInt32($dir, $at) -eq 0x02014b50) {
        $nameLen = [BitConverter]::ToUInt16($dir, $at + 28)
        $name = [Text.Encoding]::UTF8.GetString($dir, $at + 46, $nameLen)
        $found[$name] = @{
            Method = [BitConverter]::ToUInt16($dir, $at + 10)
            Packed = [long][BitConverter]::ToUInt32($dir, $at + 20)
            Header = [long][BitConverter]::ToUInt32($dir, $at + 42)
        }
        $at += 46 + $nameLen + [BitConverter]::ToUInt16($dir, $at + 30) + [BitConverter]::ToUInt16($dir, $at + 32)
    }
    $found
}

# A file of the zip, into $File.
function Expand-Part([string]$Url, $Part, [string]$File) {
    $real, $null = Find-Real $Url
    # Its own header, whose extra field may be longer than the directory's.
    $head = Get-Range $real $Part.Header ($Part.Header + 29)
    if ([BitConverter]::ToUInt32($head, 0) -ne 0x04034b50) { throw 'no file header where the archive says' }
    $dataAt = $Part.Header + 30 + [BitConverter]::ToUInt16($head, 26) + [BitConverter]::ToUInt16($head, 28)
    $bytes = Get-Range $real $dataAt ($dataAt + $Part.Packed - 1) $true
    $out = [IO.File]::Create($File)
    try {
        if ($Part.Method -eq 0) { $out.Write($bytes, 0, $bytes.Length) }
        elseif ($Part.Method -eq 8) {
            $z = [IO.Compression.DeflateStream]::new([IO.MemoryStream]::new($bytes), [IO.Compression.CompressionMode]::Decompress)
            $z.CopyTo($out)
            $z.Close()
        } else { throw "packed in a way this script does not know ($($Part.Method))" }
    } finally { $out.Close() }
}

function Test-Tested([string]$File, [string]$Hash) {
    (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -eq $Hash
}

$part = $null
try {
    $these = $makers[$Maker]
    [IO.Directory]::CreateDirectory($To) | Out-Null
    # What lies there already stays: it may be the player's own, or a newer one.
    $wanted = New-Object Collections.ArrayList
    foreach ($source in $these.Parts) {
        foreach ($file in $source.Files) {
            if (-not (Test-Path -LiteralPath (Join-Path $To $file[1]))) { [void]$wanted.Add(@($source, $file)) }
        }
    }
    $directories = @{}
    $number = 0
    foreach ($want in $wanted) {
        $number++
        $source, $file = $want
        $inside, $name, $hash = $file
        $end = Join-Path $To $name
        $short = Split-Path $name -Leaf
        [IO.Directory]::CreateDirectory((Split-Path $end -Parent)) | Out-Null
        $part = "$end.part"
        if ($source.Url) {
            if (-not $directories[$source.Url]) { $directories[$source.Url] = Get-Directory $source.Url }
            $entry = $directories[$source.Url][$inside]
            if (-not $entry) { throw "$inside is not in the archive" }
            Say "@file $number $($wanted.Count) $($entry.Packed) $short"
            Expand-Part $source.Url $entry $part
        } else {
            $r = (Ask "$($source.Folder)/$inside").GetResponse()
            try {
                Say "@file $number $($wanted.Count) $($r.ContentLength) $short"
                $out = [IO.File]::Create($part)
                try { Copy-Answer $r $out $true } finally { $out.Close() }
            } finally { $r.Close() }
        }
        if (-not (Test-Tested $part $hash)) { throw "$short is not the file this build was tested with; not kept" }
        if ($these.Signed -and $short -like 'nvngx_*.dll') {
            $sig = Get-AuthenticodeSignature -LiteralPath $part
            $who = if ($sig.SignerCertificate) { $sig.SignerCertificate.Subject } else { '' }
            if ($sig.Status -ne 'Valid' -or $who -notmatch $these.Signed) { throw "$short has no valid signature of its maker ($($sig.Status)); not kept" }
        }
        Move-Item -LiteralPath $part -Destination $end -Force
    }
    if ($these.Text) {
        $name, $hash, $text = $these.Text
        $end = Join-Path $To $name
        if (-not (Test-Path -LiteralPath $end)) {
            $part = "$end.part"
            [IO.File]::WriteAllBytes($part, [Convert]::FromBase64String($text))
            if (-not (Test-Tested $part $hash)) { throw "$name is damaged; not kept" }
            Move-Item -LiteralPath $part -Destination $end -Force
        }
    }
    exit 0
} catch {
    $why = $_.Exception
    while ($why.InnerException) { $why = $why.InnerException }
    Say "@error $($why.Message -replace '\s+', ' ')"
    if ($part) { Remove-Item -LiteralPath $part -Force -ErrorAction SilentlyContinue }
    exit 1
}
