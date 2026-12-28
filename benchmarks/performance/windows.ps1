# Measure the CLI and its descendants together, including nested Java and AAPT2 jobs.
# The parent PowerShell/Node processes and compilation are outside the measured job.
param([Parameter(Mandatory=$true)][string]$Plan)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
public static class ReleaseMeasurement {
    [StructLayout(LayoutKind.Sequential)]
    struct Accounting {
        public long User, Kernel, UserPeriod, KernelPeriod;
        public uint Faults, Total, Active, Terminated;
    }
    // JOBOBJECT_EXTENDED_LIMIT_INFORMATION ends with the peak process and job
    // commit counters. The structure occupies 144 bytes on 64-bit Windows.
    [StructLayout(LayoutKind.Explicit, Size = 144)]
    struct Limits {
        [FieldOffset(136)] public UIntPtr PeakJobMemoryUsed;
    }
    [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr CreateJobObject(IntPtr attr, string name);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool QueryInformationJobObject(IntPtr job, int kind, out Accounting info, int len, IntPtr ret);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool QueryInformationJobObject(IntPtr job, int kind, out Limits info, int len, IntPtr ret);
    [DllImport("kernel32.dll")] static extern bool TerminateJobObject(IntPtr job, uint code);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    public static object[] Run(string exe, string args) {
        if (IntPtr.Size != 8) throw new Exception("Run in 64-bit PowerShell");
        IntPtr job = CreateJobObject(IntPtr.Zero, null);
        if (job == IntPtr.Zero) throw new Win32Exception();
        try {
            using (var process = new Process()) {
                process.StartInfo = new ProcessStartInfo(exe,args) {
                    UseShellExecute = false, RedirectStandardOutput = true, RedirectStandardError = true,
                    StandardOutputEncoding = Encoding.UTF8, CreateNoWindow = true
                };
                var timer = Stopwatch.StartNew();
                process.Start();
                if (!AssignProcessToJobObject(job,process.Handle)) {
                    int code = Marshal.GetLastWin32Error();
                    if (!process.HasExited) process.Kill();
                    throw new Win32Exception(code);
                }
                var output = process.StandardOutput.ReadToEndAsync();
                var errors = process.StandardError.ReadToEndAsync();
                if (!process.WaitForExit(650000)) throw new TimeoutException();
                timer.Stop();
                Accounting usage;
                Limits limits;
                if (!QueryInformationJobObject(job,1,out usage,Marshal.SizeOf(typeof(Accounting)),IntPtr.Zero)
                    || !QueryInformationJobObject(job,9,out limits,Marshal.SizeOf(typeof(Limits)),IntPtr.Zero)) throw new Win32Exception();
                if (usage.Total < 1 || limits.PeakJobMemoryUsed.ToUInt64()==0) throw new Exception("Missing job counters");
                if (process.ExitCode < 0 || process.ExitCode > 2 || output.Result.Length==0)
                    throw new Exception("CLI failed with status " + process.ExitCode);
                return new object[] {timer.Elapsed.TotalMilliseconds,limits.PeakJobMemoryUsed.ToUInt64(),
                    usage.Total-1, process.ExitCode, output.Result};
            }
        } finally { TerminateJobObject(job,1); CloseHandle(job); }
    }
}
'@
$work = Get-Content -Encoding UTF8 -LiteralPath $Plan -Raw | ConvertFrom-Json
$utf8 = New-Object System.Text.UTF8Encoding($false)
foreach ($job in $work.runs) {
    $result = [ReleaseMeasurement]::Run($work.bin, $job.args)
    [IO.File]::WriteAllText($job.report, $result[4], $utf8)
    $row = [ordered]@{mode=$job.mode; profiles=$job.profiles; phase=$job.phase; sample=$job.sample
        ms=[math]::Round($result[0],3); peakBytes=$result[1]; subprocesses=$result[2]; exit=$result[3]}
    $json = ConvertTo-Json -InputObject $row -Compress
    [IO.File]::AppendAllText($work.samples, $json + [Environment]::NewLine, $utf8)
    Write-Output $json
    if ($result[3] -ne $job.expected) { throw "Unexpected CLI exit. Keep the sample for review." }
}
