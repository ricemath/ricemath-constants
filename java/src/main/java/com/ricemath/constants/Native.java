package com.ricemath.constants;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.StructLayout;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;

/** Calls of the C library. Each call uses its own confined arena. */
final class Native {
    private static final int ARGUMENT_SIZE = 32;
    private static final int REASON_SIZE = 96;
    private static final StructLayout DETAIL = MemoryLayout.structLayout(
        ValueLayout.JAVA_INT.withName("kind"),
        MemoryLayout.sequenceLayout(ARGUMENT_SIZE, ValueLayout.JAVA_BYTE).withName("argument"),
        MemoryLayout.sequenceLayout(REASON_SIZE, ValueLayout.JAVA_BYTE).withName("reason"));
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() { }

    /** The result of a call: the status and the detail, in memory that the arena owns. */
    static final class Call implements AutoCloseable {
        final Arena arena = Arena.ofConfined();
        final MemorySegment detail = arena.allocate(DETAIL);
        private final String function;
        private final List<Object> args = new ArrayList<>();

        Call(String function) {
            this.function = function;
        }

        Call arg(Object value) {
            args.add(value);
            return this;
        }

        MemorySegment out(long bytes) {
            return arena.allocate(bytes, 8);
        }

        MemorySegment text(String s) {
            byte[] b = s.getBytes(StandardCharsets.UTF_8);
            MemorySegment m = arena.allocate(Math.max(1, b.length));
            MemorySegment.copy(b, 0, m, ValueLayout.JAVA_BYTE, 0, b.length);
            return m;
        }

        /** Runs the function. It returns the status; the detail is written on an error. */
        int run() {
            args.add(detail);
            return invoke(function, args);
        }

        /** Runs the function and throws when the status is not 0. */
        void check() {
            if (run() != 0) {
                throw error();
            }
        }

        int kind() {
            return detail.get(ValueLayout.JAVA_INT, 0);
        }

        ConstantsException error() {
            return new ConstantsException(ErrorKind.of(kind()), cString(ARGUMENT_SIZE, 4), cString(REASON_SIZE, 4 + ARGUMENT_SIZE));
        }

        private String cString(int max, long offset) {
            int n = 0;
            while (n < max && detail.get(ValueLayout.JAVA_BYTE, offset + n) != 0) {
                n++;
            }
            byte[] b = new byte[n];
            MemorySegment.copy(detail, ValueLayout.JAVA_BYTE, offset, b, 0, n);
            return new String(b, StandardCharsets.UTF_8);
        }

        @Override
        public void close() {
            arena.close();
        }
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = Loader.lookup();
        }
        return lookup;
    }

    private static MemoryLayout layout(Object arg) {
        if (arg instanceof MemorySegment) {
            return ValueLayout.ADDRESS;
        }
        if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        }
        if (arg instanceof Short) {
            return ValueLayout.JAVA_SHORT;
        }
        if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        }
        throw new IllegalArgumentException("argument type");
    }

    @SuppressWarnings("restricted") // native access is the purpose of this class; the user enables it
    private static int invoke(String function, List<Object> args) {
        StringBuilder key = new StringBuilder(function);
        MemoryLayout[] layouts = new MemoryLayout[args.size()];
        for (int i = 0; i < layouts.length; i++) {
            layouts[i] = layout(args.get(i));
            key.append(':').append(args.get(i).getClass().getSimpleName());
        }
        MethodHandle handle = HANDLES.computeIfAbsent(key.toString(), k -> {
            MemorySegment address = lookup().find(function).orElseThrow(
                () -> new UnsatisfiedLinkError("The C library has no function " + function));
            return LINKER.downcallHandle(address, FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        });
        try {
            return (Integer) handle.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }
}
