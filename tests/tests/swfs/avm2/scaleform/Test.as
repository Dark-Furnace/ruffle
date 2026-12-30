package {
    import flash.display.Bitmap;
    import flash.display.BitmapData;
    import flash.display.Loader;
    import flash.display.MovieClip;
    import flash.display.Sprite;
    import flash.events.Event;
    import flash.events.FocusEvent;
    import flash.events.IOErrorEvent;
    import flash.events.KeyboardEvent;
    import flash.events.MouseEvent;
    import flash.net.URLRequest;
    import flash.text.TextField;
    import flash.text.TextFormat;
    import scaleform.gfx.*;

    public class Test extends MovieClip {
        public var hidden:MovieClip;
        public var shown:MovieClip;
        private var first:Sprite;
        private var second:Sprite;
        private var inner:Sprite;
        private var frames:int = 0;

        public function Test() {
            trace("isScaleform", Extensions.isScaleform, "numControllers", Extensions.numControllers);
            trace("a method that isn't replaced", Extensions.getEdgeAAMode(this));
            images();
            text();
            objects();
            focus();
            events();

            Extensions.noInvisibleAdvance = true;
            trace("noInvisibleAdvance", Extensions.noInvisibleAdvance);
            hidden.visible = false;
            addEventListener(Event.ENTER_FRAME, function(event:Event):void {
                if (++frames == 3) {
                    trace("the invisible clip moved on:", hidden.currentFrame > 1, "the other one:", shown.currentFrame > 1);
                }
            });
        }

        private function images():void {
            describe("bitmap of another size", new Picture(1, 1));
            describe("bitmap without a file", new Missing(1, 1));
            // Flash Player resets the smoothing with each new picture. The game's map relies on Scaleform not doing so.
            var smooth:Bitmap = new Bitmap(null, "auto", true);
            smooth.bitmapData = new BitmapData(1, 1);
            trace("still smooth with another picture", smooth.smoothing);
            load("img://picture?id=5");
            load("img://missing");
        }

        private function describe(name:String, data:BitmapData):void {
            trace(name, data.width, data.height, data.getPixel32(0, 0).toString(16), data.getPixel32(data.width - 1, 0).toString(16));
        }

        private function load(url:String):void {
            var loader:Loader = new Loader();
            loader.contentLoaderInfo.addEventListener(Event.COMPLETE, function(event:Event):void {
                describe(url, Bitmap(loader.content).bitmapData);
            });
            loader.contentLoaderInfo.addEventListener(IOErrorEvent.IO_ERROR, function(event:Event):void {
                trace(url, "failed");
            });
            loader.load(new URLRequest(url));
        }

        // The font's A is half as wide as the font size, and a line is as high as the font size.
        private function field(content:String, width:Number, height:Number):TextField {
            var field:TextField = new TextField();
            field.defaultTextFormat = new TextFormat("Synthetic", 20);
            field.embedFonts = true;
            field.multiline = true;
            field.width = width + 4;
            field.height = height + 4;
            field.text = content;
            return field;
        }

        private function measure(name:String, field:TextField):void {
            trace(name, Math.round(field.textWidth), "x", Math.round(field.textHeight), "size", field.getTextFormat().size,
                  TextFieldEx.getTextAutoSize(field));
        }

        private function text():void {
            var wide:TextField = field("AAAAAAAAAAAA", 96, 20);
            measure("before", wide);
            TextFieldEx.setTextAutoSize(wide, "shrink");
            measure("shrink", wide);
            wide.text = "AA";
            measure("shrink doesn't enlarge", wide);
            TextFieldEx.setTextAutoSize(wide, "fit");
            measure("fit, already full", wide);
            wide.height = 44;
            measure("fit", wide);
            wide.text = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
            measure("not below 5 points", wide);
            TextFieldEx.setTextAutoSize(wide, "none");
            measure("none", wide);

            var wrapped:TextField = field("AAA AAA AAA AAA", 40, 40);
            wrapped.wordWrap = true;
            measure("wrapped", wrapped);
            TextFieldEx.setTextAutoSize(wrapped, "shrink");
            // The font has no space, so two of the words fit beside each other from 13.3 points down.
            measure("wrapped, shrink", wrapped);

            // The leading below a line, which Flash counts in the text's height, may stick out.
            var spaced:TextField = field("A", 96, 20);
            var format:TextFormat = spaced.getTextFormat();
            format.leading = 3;
            spaced.setTextFormat(format);
            TextFieldEx.setTextAutoSize(spaced, "shrink");
            measure("leading, just fits", spaced);
            spaced.height -= 1;
            measure("leading, too low", spaced);

            for each (var align:String in ["bottom", "center", "top", "none"]) {
                var aligned:TextField = field("A\nA", 96, 60);
                TextFieldEx.setVerticalAlign(aligned, align);
                // The second line starts at 20, 30 or 40 pixels.
                trace("vertical align", TextFieldEx.getVerticalAlign(aligned), "line at 17, 27, 37, 47:",
                      aligned.getLineIndexAtPoint(6, 17), aligned.getLineIndexAtPoint(6, 27),
                      aligned.getLineIndexAtPoint(6, 37), aligned.getLineIndexAtPoint(6, 47));
            }

            for each (var fixed:String in ["top", "center", "bottom"]) {
                var sized:TextField = field("A", 96, 60);
                TextFieldEx.setVerticalAutoSize(sized, fixed);
                trace("vertical auto size", TextFieldEx.getVerticalAutoSize(sized), sized.y, sized.height);
            }

            var html:TextField = field("AA", 96, 20);
            TextFieldEx.appendHtml(html, "<b>A</b>A");
            trace("append", html.text);
            for (var i:int = 0; i < html.text.length; i++) {
                trace(i, html.getTextFormat(i, i + 1).bold);
            }
            TextFieldEx.setTextAutoSize(null, "fit");
        }

        private function box(name:String, x:Number, y:Number, size:Number, parent:Sprite):Sprite {
            var box:Sprite = new Sprite();
            box.name = name;
            box.graphics.beginFill(0);
            box.graphics.drawRect(0, 0, size, size);
            box.x = x;
            box.y = y;
            box.tabEnabled = true;
            box.focusRect = false;
            parent.addChild(box);
            return box;
        }

        private function objects():void {
            first = box("first", 0, 0, 50, this);
            second = box("second", 100, 0, 50, this);
            inner = box("inner", 10, 10, 10, second);
            top("at the inner box", 115, 15);
            InteractiveObjectEx.setHitTestDisable(inner, true);
            top("with that off", 115, 15);
            trace("its flag", InteractiveObjectEx.getHitTestDisable(inner), "hit", inner.hitTestPoint(115, 15, true));
            InteractiveObjectEx.setHitTestDisable(second, true);
            top("with its parent off", 115, 15);
            top("at the first box", 5, 5);
            InteractiveObjectEx.setHitTestDisable(inner, false);
            InteractiveObjectEx.setHitTestDisable(second, false);
        }

        private function top(what:String, x:Number, y:Number):void {
            var found:Object = Extensions.getTopMostEntity(x, y);
            trace(what, found ? found.name : found);
        }

        private function find(key:String, ...rest):void {
            var found:Object = FocusManager.findFocus.apply(null, [key].concat(rest));
            trace("find", key, found ? found.name : found);
        }

        private function focus():void {
            find("tab");
            FocusManager.setFocus(first);
            trace("focus", FocusManager.getFocus() == first, stage.focus == first);
            find("tab");
            find("shifttab");
            find("shifttab", null, true);
            find("right");
            find("left");
            find("left", null, true);
            find("tab", second);
            FocusManager.setModalClip(second);
            trace("modal clip", FocusManager.getModalClip() == second);
            find("tab");
            FocusManager.setModalClip(null);
            FocusManager.moveFocus("right");
            trace("moved to", focused());
            trace("groups", FocusManager.getControllerMaskByFocusGroup(0), FocusManager.getControllerMaskByFocusGroup(1));
            stage.focus = first;
            // The input presses Tab twice, and turns this off in between.
            FocusManager.disableFocusKeys = true;
        }

        private function focused():String {
            return stage.focus ? stage.focus.name : null;
        }

        private function events():void {
            Extensions.enabled = true;
            for each (var type:String in [MouseEvent.MOUSE_DOWN, MouseEvent.MOUSE_UP, MouseEvent.CLICK, "rightClick", "middleClick"]) {
                stage.addEventListener(type, mouse);
            }
            stage.addEventListener(KeyboardEvent.KEY_DOWN, function(event:KeyboardEvent):void {
                trace("key", event.keyCode, "extended", event is KeyboardEventEx, "focus", focused());
                if (event.keyCode == 65) {
                    FocusManager.disableFocusKeys = false;
                }
            });
            stage.addEventListener(FocusEvent.FOCUS_IN, function(event:FocusEvent):void {
                trace("focus", event.target.name, "from", event.relatedObject ? event.relatedObject.name : null, "extended", event is FocusEventEx);
            });
        }

        private function mouse(event:MouseEvent):void {
            var extended:MouseEventEx = event as MouseEventEx;
            trace(event.type, "at", event.target.name, event.localX, event.localY, "bubbles", event.bubbles,
                  extended ? "button " + extended.buttonIdx : "not extended");
        }
    }
}
