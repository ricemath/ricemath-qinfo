namespace RiceMath.Qinfo;

using System.Runtime.InteropServices;

/// <summary>The three C functions that take no error detail.</summary>
internal static unsafe partial class Native
{
    static Native() => Loader.Register();

    [LibraryImport(Library, EntryPoint = "rm_qinfo_error_kind")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial int rm_qinfo_error_kind(int code);

    [LibraryImport(Library, EntryPoint = "rm_qinfo_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial nint rm_qinfo_version();
}
