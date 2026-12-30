package {
    import flash.display.MovieClip;

    // In first.swf, linked to a symbol with two frames.
    public class First extends MovieClip {
        public function First() {
            stop();
            trace("First: name " + name);
            trace("Second in First: frames " + new Second().totalFrames);
        }
    }
}
