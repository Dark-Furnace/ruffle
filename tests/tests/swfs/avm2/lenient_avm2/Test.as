package {
    import flash.display.Sprite;
    import flash.display.MovieClip;
    import flash.geom.ColorTransform;

    // Things that Flash Player refuses. Each is in a function of its own, so that one error doesn't hide the next.
    public class Test extends MovieClip {
        public function Test() {
            var clip:MovieClip = this;
            attempt("missing property", function():* {
                var transform:Object = new ColorTransform();
                return transform.exposure;
            });
            attempt("missing property as a number", function():* {
                var transform:Object = new ColorTransform();
                return isNaN(transform.exposure);
            });
            attempt("missing method", function():* {
                var transform:Object = new ColorTransform();
                return transform.expose();
            });
            attempt("missing label", function():* {
                clip.gotoAndStop("nowhere");
                return clip.currentFrame;
            });
            attempt("vector of a later class", function():* {
                return Early.fill();
            });
            attempt("wrong class", function():* {
                var object:Object = new Sprite();
                var transform:ColorTransform = ColorTransform(object);
                return transform;
            });
        }

        private function attempt(name:String, action:Function):void {
            try {
                trace(name + ": " + action());
            } catch (error:Error) {
                trace(name + ": " + error.name + " #" + error.errorID);
            }
        }
    }
}
