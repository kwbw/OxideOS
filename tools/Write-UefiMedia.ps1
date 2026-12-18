#Requires -Version 5.1
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Tree,[Parameter(Mandatory)][string]$Iso)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
if(Test-Path -LiteralPath $Iso){throw 'ISO destination already exists'}
if(!('Oxide.MediaWriter' -as [type])){
 Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
namespace Oxide {
 public static class MediaWriter {
  public static void WriteStream(object value,string file,long bytes){
   IStream stream=(IStream)value;
   IntPtr ptr=Marshal.AllocCoTaskMem(4);
   try{
    var buffer=new byte[1024*1024];
    using(var output=new FileStream(file,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
     while(bytes>0){
      int n=(int)Math.Min(buffer.LongLength,bytes);
      Marshal.WriteInt32(ptr,0);
      stream.Read(buffer,n,ptr);
      int read=Marshal.ReadInt32(ptr);
      if(read<=0||read>n) throw new EndOfStreamException();
      output.Write(buffer,0,read);
      bytes-=read;
     }
     output.Flush(true);
    }
   }finally{Marshal.FreeCoTaskMem(ptr);}
  }
 }
}
"@
}
$efi=Join-Path $Tree 'efi\microsoft\boot\efisys.bin'
$stream=New-Object -ComObject ADODB.Stream
try{
 $stream.Type=1
 $stream.Open()
 $stream.LoadFromFile($efi)
 $boot=New-Object -ComObject IMAPI2FS.BootOptions
 $boot.Manufacturer='OxideOS'
 $boot.PlatformId=239
 $boot.Emulation=0
 $boot.AssignBootImage($stream)
 $image=New-Object -ComObject IMAPI2FS.MsftFileSystemImage
 $image.ChooseImageDefaultsForMediaType(12)
 $image.FreeMediaBlocks=12582912
 $image.FileSystemsToCreate=4
 $image.UDFRevision=0x102
 $image.VolumeName='OXIDE_VM'
 $image.BootImageOptions=$boot
 $image.Root.AddTree($Tree,$false)
 $result=$image.CreateResultImage()
 $length=[long]$result.TotalBlocks*[long]$result.BlockSize
 [Oxide.MediaWriter]::WriteStream($result.ImageStream,$Iso,$length)
 if((Get-Item -LiteralPath $Iso).Length -ne $length){throw 'Incorrect ISO size'}
}finally{$stream.Close()}
