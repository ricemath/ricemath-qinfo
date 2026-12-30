namespace RiceMath.Qinfo;

using System.Runtime.InteropServices;

/// <content>The version of the native library.</content>
public static partial class Qinfo
{
    /// <summary>Returns the version of the native library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_qinfo_version()) ?? string.Empty;
}
