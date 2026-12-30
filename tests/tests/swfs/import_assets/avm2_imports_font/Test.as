package {
    import flash.display.MovieClip;
    import flash.text.TextField;

    // Imports font.swf. The text field on the timeline names its font by the class ImportedFont.
    public class Test extends MovieClip {
        public var field:TextField;

        public function Test() {
            trace(field.text + ": embedFonts " + field.embedFonts + ", width " + field.textWidth);
        }
    }
}
