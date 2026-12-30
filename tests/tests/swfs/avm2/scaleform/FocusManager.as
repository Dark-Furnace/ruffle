package scaleform.gfx {
    import flash.display.DisplayObjectContainer;
    import flash.display.InteractiveObject;
    import flash.display.Sprite;

    public final class FocusManager {
        public static function set disableFocusKeys(value:Boolean):void {}
        public static function get disableFocusKeys():Boolean { return false; }
        public static function findFocus(key:String, parent:DisplayObjectContainer = null, loop:Boolean = false, start:InteractiveObject = null, includeFocusEnabledChars:Boolean = false, controllerIdx:uint = 0):InteractiveObject { return null; }
        public static function moveFocus(key:String, start:InteractiveObject = null, includeFocusEnabledChars:Boolean = false, controllerIdx:uint = 0):InteractiveObject { return null; }
        public static function setFocus(object:InteractiveObject, controllerIdx:uint = 0):void {}
        public static function getFocus(controllerIdx:uint = 0):InteractiveObject { return null; }
        public static function setModalClip(clip:Sprite, controllerIdx:uint = 0):void {}
        public static function getModalClip(controllerIdx:uint = 0):Sprite { return null; }
        public static function getControllerMaskByFocusGroup(group:uint):uint { return 7; }
    }
}
