package {
    import flash.display.MovieClip;
    import flash.utils.getDefinitionByName;

    // Imports first.swf, which imports second.swf. Neither import lists any assets.
    public class Test extends MovieClip {
        public var first:MovieClip;

        public function Test() {
            trace("Test: children " + numChildren);
            trace("child " + getChildAt(0) + ", frames " + MovieClip(getChildAt(0)).totalFrames);
            var second:Class = getDefinitionByName("Second") as Class;
            trace("Second by name: frames " + new second().totalFrames);
        }
    }
}
