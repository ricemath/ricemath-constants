namespace RiceMath.Constants;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input was rejected.</summary>
    InvalidInput = 1,
    /// <summary>A buffer or array was too small.</summary>
    Length = 2,
    /// <summary>A count did not fit its type.</summary>
    Overflow = 3,
    /// <summary>A pointer that must be set was null.</summary>
    NullPointer = 4,
    /// <summary>An internal error.</summary>
    Internal = 5,
}

/// <summary>The error of a call. It has the kind, the argument and the reason of the C library.</summary>
public sealed class ConstantsException : Exception
{
    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }
    /// <summary>The name of the argument that was rejected, as in the C header.</summary>
    public string Argument { get; }
    /// <summary>The rule that failed.</summary>
    public string Reason { get; }

    /// <summary>Creates the error.</summary>
    public ConstantsException(ErrorKind kind, string argument, string reason)
        : base($"{kind}: argument '{argument}': {reason}")
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
    }
}
