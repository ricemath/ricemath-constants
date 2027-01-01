import CRiceMathConstants

/// The kind of an error that the library reports.
public enum ErrorKind: Int32, Sendable {
    /// An input is not valid.
    case invalidInput = 1
    /// A buffer is too short.
    case length = 2
    /// A number is too large.
    case overflow = 3
    /// A pointer is null.
    case nullPointer = 4
    /// A fault inside the library.
    case `internal` = 5
}

/// The error that a call throws when the library rejects an input.
public struct ConstantsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The name of the argument that the library rejected.
    public let argument: String
    /// The rule that failed.
    public let reason: String

    /// Makes an error from its three parts.
    public init(kind: ErrorKind, argument: String, reason: String) {
        self.kind = kind
        self.argument = argument
        self.reason = reason
    }

    /// The kind, the argument and the reason in one line.
    public var description: String {
        "\(kind) \(argument) \(reason)"
    }
}

/// A value with its standard uncertainty, both in the unit of the constant.
public struct Measured: Sendable, Equatable {
    /// The value.
    public let value: Double
    /// The standard uncertainty. It is 0 for an exact constant.
    public let stdDev: Double
}

/// A value with its standard uncertainty, as `Float`.
public struct MeasuredFloat: Sendable, Equatable {
    /// The value.
    public let value: Float
    /// The standard uncertainty. It is 0 for an exact constant.
    public let stdDev: Float

    init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    init(_ m: Measured) {
        value = Float(m.value)
        stdDev = Float(m.stdDev)
    }
}

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func fail(_ detail: rm_constants_detail, kind: Int32) -> ConstantsError {
    ConstantsError(
        kind: ErrorKind(rawValue: kind) ?? .internal,
        argument: text(detail.argument),
        reason: text(detail.reason))
}

func check(_ status: Int32, _ detail: rm_constants_detail) throws {
    if status != 0 {
        throw fail(detail, kind: status)
    }
}

func index(_ c: Int) throws -> UInt32 {
    guard let i = UInt32(exactly: c) else {
        throw ConstantsError(kind: .invalidInput, argument: "c", reason: "the index is not a constant of the table")
    }
    return i
}

func year(_ y: Int, _ name: String = "year") throws -> UInt16 {
    guard let v = UInt16(exactly: y) else {
        throw ConstantsError(kind: .invalidInput, argument: name, reason: "a year is a whole number from 0 to 65535")
    }
    return v
}
