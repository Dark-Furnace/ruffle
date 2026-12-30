package {
    // The host fills these fields. `unknown` is one that it doesn't know.
    public class Slots {
        public var add:Function = function(...args):* { return "placeholder"; };
        public var fail:Function = null;
        public var unknown:Function = function():* { return "placeholder"; };
        public var count:int = 0;
        private var hidden:int = 1;
    }
}
