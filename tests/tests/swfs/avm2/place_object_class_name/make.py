"""Builds the movies of the tests place_object_class_name, external_object_references, lenient_avm2, lenient_avm2_off, scaleform, scaleform_off,
scaleform_text_alpha, scaleform_text_alpha_off, import_assets/avm2_imports_avm2 and import_assets/avm2_imports_font.

Usage: make.py <playerglobal_import.abc from a build of ruffle_core>
"""
import pathlib
import struct
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
IMPORTS = HERE.parents[1] / 'import_assets/avm2_imports_avm2'
FONT = HERE.parents[1] / 'import_assets/avm2_imports_font'
REFERENCES = HERE.parent / 'external_object_references'
LENIENT = HERE.parent / 'lenient_avm2'
SCALEFORM = HERE.parent / 'scaleform'
TEXT_ALPHA = HERE.parent / 'scaleform_text_alpha'
ASC = HERE.parents[4] / 'tools/asc/asc.jar'
GLOBALS = pathlib.Path(sys.argv[1]).resolve()
END, SHOW_FRAME = b'\0\0', b'\x40\0'


def tag(code, data):
    return struct.pack('<HI', code << 6 | 63, len(data)) + data


def text(s):
    return s.encode() + b'\0'


def abc(folder, *names, uses=()):
    """Compiles classes into one DoAbc2 tag. The last one may use the others, and those in `uses`."""
    with tempfile.TemporaryDirectory() as tmp:
        for n in (*uses, *names):
            pathlib.Path(tmp, n + '.as').write_text((folder / (n + '.as')).read_text())
        asc = ['java', '-classpath', str(ASC), 'macromedia.asc.embedding.Main', '-AS3', '-import', str(GLOBALS)]
        imports = []
        for n in uses:
            subprocess.run([*asc, n + '.as'], cwd=tmp, check=True, stdout=subprocess.DEVNULL)
            imports += ['-import', n + '.abc']
        inputs = [a for n in names[:-1] for a in ('-in', n + '.as')]
        subprocess.run([*asc, *imports, *inputs, names[-1] + '.as'], cwd=tmp, check=True, stdout=subprocess.DEVNULL)
        return tag(82, struct.pack('<I', 1) + text('') + pathlib.Path(tmp, names[-1] + '.abc').read_bytes())


def symbols(**links):
    return tag(76, struct.pack('<H', len(links)) + b''.join(struct.pack('<H', i) + text(n) for n, i in links.items()))


def sprite(character, frames):
    return tag(39, struct.pack('<HH', character, frames) + SHOW_FRAME * frames + END)


def place(depth, class_name, name):
    """PlaceObject3 with a class name and an instance name, but no character ID or move flag."""
    return tag(70, struct.pack('<HH', 0x0820, depth) + text(class_name) + text(name))


def remove(depth):
    return tag(28, struct.pack('<H', depth))


def imports(url):
    return tag(71, text(url) + b'\1\0' + struct.pack('<H', 0))


def box(width, height):
    """The shape of a glyph: a filled box that stands on the baseline."""
    def edge(vertical, length):
        return '11' + format(13, '04b') + '0' + str(vertical) + format(length & 0x7fff, '015b')
    start = '0' + '00101' + format(15, '05b') + '0' * 30 + '1'  # move to 0, 0 and use the fill on the right
    bits = start + edge(1, -height) + edge(0, width) + edge(1, height) + edge(0, -width) + '0' * 6
    return b'\x10' + int(bits + '0' * (-len(bits) % 8), 2).to_bytes((len(bits) + 7) // 8, 'big')


def font(character, name, shape=b'\x10\0'):
    """DefineFont3 with an A that is half an em (of 1024 * 20 units) wide. Its shape is empty if none is given."""
    glyphs = struct.pack('<HHH', 1, 4, 4 + len(shape)) + shape  # count, offset of the shape, offset of the codes, shape
    layout = struct.pack('<HHhh', 16384, 4096, 0, 10240) + b'\x08\0' + struct.pack('<H', 0)
    return tag(75, struct.pack('<HBBB', character, 0x84, 0, len(name)) + name.encode() + glyphs + b'A\0' + layout)


def rectangle(width, height):
    bits = format(15, '05b') + ''.join(format(v * 20, '015b') for v in (0, width, 0, height))
    return int(bits + '0' * (-len(bits) % 8), 2).to_bytes((len(bits) + 7) // 8, 'big')


def edit_text(character, font_class, size, content, color=b''):
    """DefineEditText of 200 x 50 pixels with a font class, embedded fonts, an initial text and perhaps a color (RGBA)."""
    bounds = rectangle(200, 50)
    flags = 1 << 15 | 1 << 8 | 1 << 7 | bool(color) << 2
    return tag(37, struct.pack('<H', character) + bounds + struct.pack('<H', flags) + text(font_class)
               + struct.pack('<H', size * 20) + color + text('') + text(content))


def place_character(depth, character, name):
    return tag(26, struct.pack('<BHH', 0x22, depth, character) + text(name))


def external_image(character, width, height, file):
    """Scaleform's DefineExternalImage2 for a DDS file."""
    return tag(1009, struct.pack('<IHHH', character, 14, width, height) + b'\0' + bytes([len(file)]) + file.encode())


def movie(path, frames, *tags, version=10):
    header = bytes([0x08, 0]) + struct.pack('<HH', 24 << 8, frames)  # an empty stage of one bit each
    body = header + tag(69, struct.pack('<I', 8)) + b''.join(tags) + END
    path.write_bytes(b'FWS' + bytes([version]) + struct.pack('<I', len(body) + 8) + body)


def scaleform_movie(path, frames, *tags):
    """A movie as Scaleform's exporter writes it: its record of itself comes first, and a few bytes follow the end."""
    header = rectangle(200, 100) + struct.pack('<HH', 24 << 8, frames)
    body = header + tag(1000, struct.pack('<H', 0x401)) + tag(69, struct.pack('<I', 8)) + b''.join(tags) + END
    path.write_bytes(b'GFX\x0b' + struct.pack('<I', len(body) + 8) + body + b'left over')


movie(HERE / 'test.swf', 3,
      sprite(1, 3), abc(HERE, 'Linked', 'Plain', 'Test'), symbols(Linked=1, Test=0),
      place(1, 'Linked', 'linked'), place(2, 'Plain', 'plain'), SHOW_FRAME,
      remove(1), SHOW_FRAME,
      place(3, 'Plain', 'other'), SHOW_FRAME)

movie(IMPORTS / 'second.swf', 1, sprite(1, 4), abc(IMPORTS, 'Second'), symbols(Second=1), SHOW_FRAME)
movie(IMPORTS / 'first.swf', 1, imports('second.swf'),
      sprite(1, 2), abc(IMPORTS, 'First', uses=['Second']), symbols(First=1), SHOW_FRAME)
movie(IMPORTS / 'test.swf', 1, imports('first.swf'),
      abc(IMPORTS, 'Test'), symbols(Test=0), place(1, 'First', 'first'), SHOW_FRAME)

movie(FONT / 'font.swf', 1, font(1, 'Synthetic'), abc(FONT, 'ImportedFont'), symbols(ImportedFont=1), SHOW_FRAME)
movie(FONT / 'test.swf', 1, imports('font.swf'), edit_text(1, 'ImportedFont', 20, 'AAA'),
      abc(FONT, 'Test'), symbols(Test=0), place_character(1, 1, 'field'), SHOW_FRAME)

movie(REFERENCES / 'test.swf', 1, abc(REFERENCES, 'Slots', 'Test'), symbols(Test=0), SHOW_FRAME)

for folder in LENIENT, HERE.parent / 'lenient_avm2_off':  # the same movie, with and without the option
    movie(folder / 'test.swf', 1, abc(LENIENT, 'Early'), abc(LENIENT, 'Test', uses=['Early']), symbols(Test=0), SHOW_FRAME, version=12)

EXTENSIONS = ['Extensions', 'FocusManager', 'InteractiveObjectEx', 'TextFieldEx', 'MouseEventEx', 'KeyboardEventEx', 'FocusEventEx']
for folder in SCALEFORM, HERE.parent / 'scaleform_off':
    scaleform_movie(folder / 'test.swf', 1, external_image(1, 4, 2, 'picture.dds'), external_image(2, 4, 2, 'missing.dds'),
                    font(3, 'Synthetic'), sprite(4, 9), abc(SCALEFORM, *EXTENSIONS),
                    abc(SCALEFORM, 'Picture', 'Missing', 'Test', uses=EXTENSIONS), symbols(Picture=1, Missing=2, Test=0),
                    place_character(1, 4, 'hidden'), place_character(2, 4, 'shown'), SHOW_FRAME)

for folder in TEXT_ALPHA, HERE.parent / 'scaleform_text_alpha_off':
    scaleform_movie(folder / 'test.swf', 1, font(1, 'Synthetic', box(10240, 14000)), abc(TEXT_ALPHA, 'BoxFont', 'Test'), symbols(BoxFont=1, Test=0),
                    edit_text(2, 'BoxFont', 40, 'A', b'\xff\xff\xff\x33'), edit_text(3, 'BoxFont', 40, 'A', b'\xff\xff\xff\xff'),
                    place_character(1, 2, 'faint'), place_character(2, 3, 'solid'), SHOW_FRAME)
