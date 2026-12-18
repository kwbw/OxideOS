#Requires -Version 5.1
[CmdletBinding()]
param(
 [ValidateSet('baseline','oxide')][string]$Scenario='baseline',
 [ValidateRange(3,300)][int]$Samples=15,
 [ValidateRange(1,30)][int]$IntervalSeconds=1,
 [Parameter(Mandatory)][string]$Output
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if(Test-Path -LiteralPath $Output){throw 'Choose a new JSON file'}
if(!('Oxide.Snapshot' -as [type])){
 Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
namespace Oxide {
 public static class Snapshot {
  [DllImport("kernel32.dll",SetLastError=true)] static extern bool GetSystemTimes(out long idle,out long kernel,out long user);
  [StructLayout(LayoutKind.Sequential)] struct Memory {
   public uint length,load;
   public ulong total,available,page,pagefree,space,spacefree,extended;
  }
  [DllImport("kernel32.dll",SetLastError=true)] static extern bool GlobalMemoryStatusEx(ref Memory memory);
  public static long[] Read(){
   long idle,kernel,user; Memory mem=new Memory();
   mem.length=(uint)Marshal.SizeOf(typeof(Memory));
   if(!GlobalMemoryStatusEx(ref mem)||!GetSystemTimes(out idle,out kernel,out user)) throw new System.ComponentModel.Win32Exception();
   return new long[]{kernel+user,idle,(long)mem.total,(long)mem.available};
  }
 }
}
"@
}
$os=Get-CimInstance Win32_OperatingSystem
$disk=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='$($os.SystemDrive)'"
$boot=$null
try{
 $evt=Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Diagnostics-Performance/Operational';Id=100} -MaxEvents 1 -ErrorAction Stop
 if($evt.TimeCreated -ge $os.LastBootUpTime){
  $node=([xml]$evt.ToXml()).Event.EventData.Data|Where-Object {$_.Name -eq 'BootTime'} |Select-Object -First 1
  if ($node){$boot=[long]$node.'#text'}
 }
}catch{$boot=$null}
function Get-OxideFootprint{
 $all=@(Get-Process)
 $apps=@($all|Where-Object {$_.ProcessName -in @('oxide-start','oxide-monitor','oxide-photos','oxide-files','oxide-writer','oxide-browser')})
 $mem=0L
 foreach($p in $apps){$mem+=$p.PrivateMemorySize64}
 $processors=$all.Count
 foreach($p in $all){$p.Dispose()}
 [pscustomobject]@{Count=$processors;OxideCount=$apps.Count;PrivateMiB=[Math]::Round($mem/1MB,2)}
}
function Get-OxideMedian([double[]]$Values){
 $ordered=@($Values|Sort-Object)
 $i=[int][math]::Floor($ordered.Count/2)
 if($ordered.Count%2){return $ordered[$i]}
 [math]::Round(($ordered[$i-1]+$ordered[$i])/2,3)
}
$footprint=Get-OxideFootprint
if($Scenario -eq 'baseline' -and $footprint.OxideCount -gt 0){throw 'Close Oxide apps before the baseline'}
if($Scenario -eq 'oxide' -and $footprint.OxideCount -eq 0){throw 'Open the Oxide apps to measure first'}
$origin=[datetime]::UtcNow
$watch=[Diagnostics.Stopwatch]::StartNew()
$last=[Oxide.Snapshot]::Read()
$rows=@(for($i=0;$i -lt $Samples;$i++){
 Start-Sleep -Seconds $IntervalSeconds
 $now=[Oxide.Snapshot]::Read()
 $dt=$now[0]-$last[0]
 if($dt -le 0){throw 'Invalid system time counter interval'}
 $cpu=[Math]::Round(100.0*(1.0-($now[1]-$last[1])/$dt),3)
 $last=$now
 $fp=Get-OxideFootprint
 if($fp.OxideCount -ne $footprint.OxideCount){throw 'Oxide process count changed during sampling'}
 [ordered]@{elapsedMs=$watch.ElapsedMilliseconds;cpuPercent=$cpu;usedMiB=[Math]::Round(($now[2]-$now[3])/1MB,2);processCount=$fp.Count;oxideCount=$fp.OxideCount;oxidePrivateMiB=$fp.PrivateMiB}
})
$report=[ordered]@{
 schema=1;scenario=$Scenario;sampleStartUtc=$origin.ToString('o');intervalSeconds=$IntervalSeconds
 windowsBuild=$os.BuildNumber;logicalCpu=[Environment]::ProcessorCount;memoryMiB=[Math]::Round($last[2]/1MB)
 diskFreeGiB=[Math]::Round($disk.FreeSpace/1GB,2);bootTimeMs=$boot
 median=[ordered]@{cpuPercent=Get-OxideMedian $rows.cpuPercent;usedMiB=Get-OxideMedian $rows.usedMiB;processCount=Get-OxideMedian $rows.processCount;oxidePrivateMiB=Get-OxideMedian $rows.oxidePrivateMiB}
 samples=$rows
}
$destination=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
$stream=[IO.File]::Open($destination,[IO.FileMode]::CreateNew)
try{
 $bytes=[Text.Encoding]::UTF8.GetBytes(($report|ConvertTo-Json -Depth 6))
 $stream.Write($bytes,0,$bytes.Length)
}finally{$stream.Dispose()}
$report.median|ConvertTo-Json -Compress
