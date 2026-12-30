package __ruffle__ {
    // Owns a function of the host. Movies get the method `call`, bound to an instance.
    [Ruffle(Abstract)]
    public final class HostFunction {
        public native function call(...arguments):*;
    }
}
