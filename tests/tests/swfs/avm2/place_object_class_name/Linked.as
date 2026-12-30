package {
    import flash.display.MovieClip;

    // Linked to a symbol with three frames.
    public class Linked extends MovieClip {
        public function Linked() {
            stop();
            trace("Linked: name " + name + ", parent " + parent);
        }
    }
}
