package {
    // `Late` is defined after this class, so it is still null when `list` gets its value.
    public class Early {
        public static var list:Vector.<Late> = new Vector.<Late>();

        public static function fill():int {
            list.push(new Late());
            return list[0].number;
        }
    }
}

class Late {
    public var number:int = 7;
}
