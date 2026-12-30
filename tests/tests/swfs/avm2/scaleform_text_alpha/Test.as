package {
    import flash.display.BitmapData;
    import flash.display.MovieClip;
    import flash.text.TextField;

    // The file gives one field a color with an alpha of 0x33. Scaleform draws its text that faint. Flash Player ignores the alpha.
    public class Test extends MovieClip {
        public var faint:TextField;
        public var solid:TextField;

        public function Test() {
            addEventListener("enterFrame", check);
        }

        private function check(event:Object):void {
            removeEventListener("enterFrame", check);
            describe("faint", faint);
            describe("solid", solid);
            faint.text = "AA";
            describe("faint, new text", faint);
            faint.textColor = 0xff0000;
            describe("faint, new color", faint);
        }

        private function describe(name:String, field:TextField):void {
            var data:BitmapData = new BitmapData(60, 50, true, 0);
            data.draw(field);
            trace(name, data.getPixel32(10, 20).toString(16));
        }
    }
}
