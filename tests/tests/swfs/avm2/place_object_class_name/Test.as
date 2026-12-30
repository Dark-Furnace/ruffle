package {
    import flash.display.MovieClip;
    import flash.events.Event;

    // Frame 1 places Linked and Plain by class name. Frame 2 removes Linked. Frame 3 places another Plain.
    public class Test extends MovieClip {
        public var linked:Linked;
        public var plain:Plain;
        public var other:Plain;

        public function Test() {
            trace("Test: linked " + linked + ", plain " + plain);
            trace("linked has " + linked.totalFrames + " frames, x " + linked.x);
            trace("children " + numChildren);
            addEventListener(Event.EXIT_FRAME, frame);
        }

        private function report(what:String):void {
            var names:Array = [];
            for (var i:int = 0; i < numChildren; i++) names.push(getChildAt(i).name + " " + getChildAt(i));
            trace(what + ": " + names.join(", "));
        }

        private function frame(e:Event):void {
            report("frame " + currentFrame);
            if (currentFrame == 3) {
                removeEventListener(Event.EXIT_FRAME, frame);
                gotoAndStop(1);
                report("back to 1");
                gotoAndStop(3);
                report("on to 3");
            }
        }
    }
}
