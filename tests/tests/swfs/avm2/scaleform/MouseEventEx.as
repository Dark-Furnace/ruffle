package scaleform.gfx {
    import flash.events.MouseEvent;

    public final class MouseEventEx extends MouseEvent {
        public var mouseIdx:uint = 0;
        public var buttonIdx:uint = 0;
        public function MouseEventEx(type:String) { super(type); }
    }
}
