#Requires -Version 5.1
[CmdletBinding()]
param(
 [Parameter(Mandatory)][ValidateSet('Register','Remove','Status')][string]$Action,
 [Parameter(Mandatory)][string]$Package
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$packageDir=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Package)
$exe=Join-Path $packageDir 'oxide-photos.exe'
if($exe -match '["%]'){throw 'Use a plain package path'}
$progid='OxideOS.Photos.1'
$base='Software\Classes'
$hive=[Microsoft.Win32.Registry]::CurrentUser
$exts=@('.jpg','.jpeg','.png','.webp','.gif','.bmp')
$entries=[ordered]@{}
$entries[$progid]=@('','Oxide Photos')
$entries["$progid\shell\open\command"]=@('',('"'+$exe+'" "%1"'))
foreach($ext in $exts){$entries["$ext\OpenWithProgids"]=@($progid,'')}
$journal="Software\OxideOS\PhotoRegistration"
function Read-OxideValue([string]$Path,[string]$Name){
 $k=$hive.OpenSubKey($Path)
 if ($null -ne $k){
  try {if($k.GetValueNames() -contains $Name){
   if($k.GetValueKind($Name) -ne [Microsoft.Win32.RegistryValueKind]::String){throw "Unexpected value type $Path"}
   return $k.GetValue($Name)
  }}finally{$k.Dispose()}
 }
}
function Test-OxideKey([string]$Path){
 $k=$hive.OpenSubKey($Path)
 if($null -eq $k){return $false}
 $k.Dispose();return $true
}
function Set-OxideValue([string]$Path,[string]$Name,[string]$Value){
 $k=$hive.CreateSubKey($Path)
 try{$k.SetValue($Name,$Value,[Microsoft.Win32.RegistryValueKind]::String)}finally{$k.Dispose()}
}
function Remove-EmptyOxideKey([string]$Path){
 $k=$hive.OpenSubKey($Path)
 if ($null -eq $k){return}
 try{$empty=($k.SubKeyCount -eq 0 -and $k.ValueCount -eq 0)}finally{$k.Dispose()}
 if($empty){$hive.DeleteSubKey($Path,$false)}
}
$keys=@($progid,"$progid\shell","$progid\shell\open","$progid\shell\open\command")
foreach($ext in $exts){$keys+=$ext;$keys+="$ext\OpenWithProgids"}
$state=Read-OxideValue $journal 'Plan'
if ($null -ne $state){
 $plan=$state|ConvertFrom-Json
 if($plan.exe -ne $exe){throw 'Another package owns the registration. Remove it from that folder first.'}
}
if ($Action -eq 'Status'){
 $ready=$null -ne $state
 foreach($path in $entries.Keys){
  $pair=$entries[$path]
  $ready=$ready -and ((Read-OxideValue "$base\$path" $pair[0]) -ceq $pair[1])
 }
 [pscustomobject]@{Registered=$ready;Executable=$exe}
 return
}
function Remove-OxideRegistration {
 foreach($path in $entries.Keys){
  $pair=$entries[$path]
  $existing=Read-OxideValue "$base\$path" $pair[0]
  if ($null -ne $existing -and $existing -cne $pair[1]){throw "Changed externally: $path. Preserving values."}
 }
 foreach($path in $entries.Keys){
  $pair=$entries[$path]
  $k=$hive.OpenSubKey("$base\$path",$true)
  if($null -ne $k){try{$k.DeleteValue($pair[0],$false)}finally{$k.Dispose()}}
 }
 for($i=$keys.Length-1;$i -ge 0;$i--){
  if($plan.created -contains $keys[$i]){Remove-EmptyOxideKey "$base\$($keys[$i])"}
 }
 $k=$hive.OpenSubKey($journal,$true)
 try{$k.DeleteValue('Plan',$false)}finally{$k.Dispose()}
 Remove-EmptyOxideKey $journal
 if($plan.createdRoot){Remove-EmptyOxideKey 'Software\OxideOS'}
}
if ($Action -eq 'Register'){
 if (!(Test-Path -LiteralPath $exe -PathType Leaf)){throw 'Missing Photos'}
 $hash=(Get-FileHash -LiteralPath $exe).Hash
 if(@(Get-Content -LiteralPath (Join-Path $packageDir 'SHA256SUMS.txt')) -notcontains "$hash  oxide-photos.exe"){throw 'Invalid Photos checksum'}
 if($null -ne $state){throw 'Already registered or incomplete. Use Status or Remove.'}
 if(Test-OxideKey "$base\$progid"){throw 'ProgID already in use'}
 foreach($path in $entries.Keys){
  if ($null -ne (Read-OxideValue "$base\$path" $entries[$path][0])){throw "Value already exists: $path"}
 }
 $plan=[pscustomobject]@{exe=$exe;created=@($keys|Where-Object {!(Test-OxideKey "$base\$_")});createdRoot=!(Test-OxideKey 'Software\OxideOS')}
 Set-OxideValue $journal 'Plan' ($plan|ConvertTo-Json -Compress)
 try{
  foreach($path in $entries.Keys){
   $pair=$entries[$path]
   Set-OxideValue "$base\$path" $pair[0] $pair[1]
  }
 }catch{Remove-OxideRegistration;throw}
}else{
 if($null -eq $state){return}
 Remove-OxideRegistration
}
if(!('Oxide.NotifyShell' -as [type])){
 Add-Type -Namespace Oxide -Name NotifyShell -MemberDefinition '[System.Runtime.InteropServices.DllImport("shell32.dll")] public static extern void SHChangeNotify(int id, uint flags, System.IntPtr a, System.IntPtr b);'
}
[Oxide.NotifyShell]::SHChangeNotify(0x08000000,0,[IntPtr]::Zero,[IntPtr]::Zero)
