package {
    import flash.display.Sprite;
    import flash.external.ExternalInterface;

    // tests.rs is the host. It receives `slots` itself, and changes it.
    public class Test extends Sprite {
        private var slots:Slots = new Slots();
        private var log:Array = [];

        public function Test() {
            var add:Function = slots.add;
            trace("returned the same object: " + (ExternalInterface.call("register", slots, [this, 1]) === slots));
            trace("add replaced: " + (slots.add !== add) + ", is Function: " + (slots.add is Function));
            trace("add(1, 2.5): " + slots.add(1, 2.5));
            trace("add.apply: " + slots.add.apply(null, [3, 4]));
            trace("unknown: " + slots.unknown());
            trace("count: " + slots.count);
            try {
                slots.fail(this);
            } catch (e:Error) {
                trace("caught " + e + ", log " + log);
            }
        }

        // The host calls this while the movie is calling it, and later between frames.
        public function note(text:String, other:Object):String {
            log.push(text);
            return text + " " + (other === this) + " " + log.length;
        }

        public function throws():void {
            throw new ArgumentError("from the movie");
        }
    }
}
