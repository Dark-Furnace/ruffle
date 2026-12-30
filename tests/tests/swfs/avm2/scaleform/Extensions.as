package scaleform.gfx {
    import flash.display.DisplayObject;

    // The methods do nothing here, as in the classes that movies made for Scaleform contain.
    public final class Extensions {
        public static function set enabled(value:Boolean):void {}
        public static function get enabled():Boolean { return false; }
        public static function set noInvisibleAdvance(value:Boolean):void {}
        public static function get noInvisibleAdvance():Boolean { return false; }
        public static function getTopMostEntity(x:Number, y:Number, testAll:Boolean = true):DisplayObject { return null; }
        public static function getMouseTopMostEntity(testAll:Boolean = true, mouseIndex:uint = 0):DisplayObject { return null; }
        public static function get numControllers():uint { return 7; }
        public static function get isScaleform():Boolean { return false; }
        public static function getEdgeAAMode(object:DisplayObject):uint { return 9; }
    }
}
