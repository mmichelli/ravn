#!/usr/bin/env python3
"""Draws Ravn's pictures as SVG:  python3 web/draw.py

The app icon (packaging/no.michelli.Ravn.svg), the same mark for the site, six scenes by day and by
evening, and the landscapes behind the coloured bands.  The rules are Elg's (its docs/design-system.md):
flat shapes without outlines, animals and no people, no text, and one small joke.

A thing is drawn with one clear outline and two or three tones: its own, its shade on the side away from the
sun (which is up on the right), and a light where it matters.  No texture: no hairs, specks, scales or grain.
Empty ground is part of the picture.  Look at it small; what cannot be seen there should not be drawn.

The icon is neither clipped nor masked: some desktops draw a clipped area black."""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
IMG = os.path.join(HERE, "..", "site", "img")
ICON = os.path.join(HERE, "..", "packaging", "no.michelli.Ravn.svg")

DAY = dict(sky="#D5E2E3", sky2="#F1EFE2", sun="#F6DE97", sun2="#FBEFC4", cloud="#FBFAF4", far="#C3D0D5", fell="#A9BAC3", fell2="#8FA3AF", snow="#FAFBFA", snow2="#DCE6EA", wood="#7F9A90", wood2="#5F7F76", water="#C9DBDE", glint="#EAF2F1",
           heath="#9C86A6", heath2="#84709A", ground="#C9CD9F", ground2="#B3BB88", grass="#7F9152", shade="#98A06D", rock="#AFAEB3", rock2="#8B8A95", rock3="#74737F",
           ink="#1B1729", body="#2C2743", wing="#3D3661", wing2="#544B82", sheen="#7A70B0", leg="#4F4966", bill="#66607F", bill2="#443E5B", bill3="#948EAE", iris="#6B4428",
           paper="#FFFDF6", paper2="#E3DED2", line="#B3B0BC", mark="#9A4A83", mark2="#773564", teal="#3F7F86", teal2="#2F656C", box="#CF9252", box2="#A9693A", box3="#E3B27A", metal="#F1ECDF", metal2="#C6BFB0", reel="#3A3450",
           log="#B57A47", log2="#8F5C34", log3="#CC9562", dark="#4A2F1E", turf="#93A562", turf2="#74894A", birch="#F5F3EC", birch2="#D9D5CF", bark="#4B4650", leaf="#D9B54A", leaf2="#B9942F", leaf3="#EACD72",
           fox="#DC6E35", fox2="#B8501F", fox3="#EC8F52", cream="#FCEEDA", cream2="#EBD3B4", hare="#BF956E", hare2="#9B7552", hare3="#D6B08A", eye="#2A1D16", pencil="#E9AE33", pencil2="#C48A1E", key="#D3A43A", key2="#F0CF73", iron="#3A3450", wall="#EBD6AE", wall2="#DBC093")
EVENING = dict(DAY, sky="#1F1E3A", sky2="#4C4570", sun="#F0E5C6", sun2="#F8F1DC", cloud="#3A375C", far="#44466C", fell="#3C4068", fell2="#30345A", snow="#A6AECB", snow2="#7780A6", wood="#2C3352", wood2="#222843", water="#50568A", glint="#8890B8",
               heath="#5A4871", heath2="#463A5E", ground="#46504F", ground2="#38423F", grass="#2A3432", shade="#2B3332", rock="#73748B", rock2="#56576F", rock3="#444559",
               ink="#0B0912", body="#191527", wing="#2D2747", wing2="#443C6E", sheen="#6F67A6", leg="#7A7592", bill="#7F799C", bill2="#575171", bill3="#ABA5C4",
               paper="#F0ECDF", paper2="#C3BEB8", line="#97949F", mark="#A3558C", mark2="#7D3B6A", teal="#4B8E95", teal2="#366E75", box="#B87F47", box2="#8B5930", box3="#CF9E69", metal="#DAD5C7", metal2="#A29C98", reel="#2A253C",
               log="#84593A", log2="#65432C", log3="#9F714D", dark="#2C1C14", turf="#64744B", turf2="#4C5B3A", birch="#CFCDD2", birch2="#9F9BAA", bark="#35313D", leaf="#AB9040", leaf2="#846E2C", leaf3="#C9AE5B",
               fox="#C8602F", fox2="#984321", fox3="#DB7F4A", cream="#EBDBC8", cream2="#C6AE96", hare="#A6815F", hare2="#7E5F45", hare3="#BF9B7B", iron="#211C31", wall="#6E503E", wall2="#5A3F30")


# ---- Marks on paper. ----

def n(v):
    return f"{v:.1f}".rstrip("0").rstrip(".") if v % 1 else f"{v:g}"


def mix(a, b, t):
    return "#" + "".join(f"{round(int(a[i:i + 2], 16) * (1 - t) + int(b[i:i + 2], 16) * t):02X}" for i in (1, 3, 5))


def p(d, fill, more=""):
    return f'<path fill="{fill}" d="{d}"{more}/>'


def c(x, y, r, fill, more=""):
    return f'<circle cx="{n(x)}" cy="{n(y)}" r="{n(r)}" fill="{fill}"{more}/>'


def e(x, y, rx, ry, fill, turn=0):
    return f'<ellipse cx="{n(x)}" cy="{n(y)}" rx="{n(rx)}" ry="{n(ry)}" fill="{fill}"' + (f' transform="rotate({n(turn)} {n(x)} {n(y)})"' if turn else "") + "/>"


def box(x, y, wide, high, fill, round_=0):
    return f'<rect x="{n(x)}" y="{n(y)}" width="{n(wide)}" height="{n(high)}" fill="{fill}"' + (f' rx="{n(round_)}"' if round_ else "") + "/>"


def line(d, colour, wide, more=""):
    return f'<path fill="none" stroke="{colour}" stroke-width="{n(wide)}" stroke-linecap="round" stroke-linejoin="round" d="{d}"{more}/>'


def g(body, x=0, y=0, scale=1.0, flip=False, turn=0):
    return f'<g transform="translate({n(x)} {n(y)}) scale({-scale if flip else scale:g} {scale:g})' + (f' rotate({turn})' if turn else "") + f'">{body}</g>'


NAMES = [0]


def name():
    NAMES[0] += 1
    return f"n{NAMES[0]}"


def lit(outline, fill, tones):
    """One outline in its own colour, and the tones that fall on it, kept inside it."""
    key = name()
    return f'<clipPath id="{key}"><path d="{outline}"/></clipPath>' + p(outline, fill) + f'<g clip-path="url(#{key})">{tones}</g>'


def fade(top, foot, along=False):
    """A colour that goes over into another, down or along: (definition, what to fill with)."""
    key = name()
    stops = "".join(f'<stop offset="{o}" stop-color="{colour}" stop-opacity="{a}"/>' for o, (colour, a) in enumerate((top, foot)))
    return f'<linearGradient id="{key}" x1="0" y1="0" x2="{int(along)}" y2="{int(not along)}">{stops}</linearGradient>', f"url(#{key})"


def glow(x, y, r, colour, strong):
    key = name()
    return f'<radialGradient id="{key}"><stop offset="0" stop-color="{colour}" stop-opacity="{strong}"/><stop offset="1" stop-color="{colour}" stop-opacity="0"/></radialGradient>' + c(x, y, r, f"url(#{key})")


def blade(x, y, length, wide, angle, late=.72):
    """A feather or a leaf: narrow at the root, widest late, softly pointed."""
    a = math.radians(angle)

    def at(f, s):
        u, v = length * f, wide * s
        return f"{n(x + u * math.cos(a) - v * math.sin(a))} {n(y + u * math.sin(a) + v * math.cos(a))}"
    return f"M{n(x)} {n(y)}C{at(.25, -.6)} {at(late, -.68)} {at(1, 0)}C{at(late + .06, .55)} {at(.25, .6)} {n(x)} {n(y)}Z"


def save(path, wide, high, body):
    with open(path, "w") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {wide} {high}" width="{wide}" height="{high}">{body}</svg>\n')
    print(f"{os.path.relpath(path, os.path.join(HERE, '..'))}  {os.path.getsize(path) / 1024:.1f} kB")


# ---- The raven: heavy bill, shaggy throat, a wedge of a tail. ----

def raven(k, held="", eye=(0, 0)):
    """Standing, facing left; its feet are at y=520, its bill ends at x=-20."""
    def leg(x, foot):
        return line(f"M{x} 450L{foot} 512M{foot} 512H{foot - 36}M{foot} 512L{foot - 20} 519M{foot} 512H{foot + 24}", k["leg"], 13)
    tail = p(blade(430, 404, 226, 58, 27), k["ink"]) + p(blade(436, 384, 232, 58, 32), k["body"]) + p(blade(446, 366, 214, 52, 37), k["wing"])
    outline = ("M208 38C288 32 338 84 348 156C436 190 520 282 548 372C552 440 480 482 394 482C302 482 236 452 204 400C192 398 178 390 168 378C180 372 186 362 186 350"
               "C168 350 150 340 140 324C154 320 164 310 166 298C148 294 134 282 126 264C140 262 148 254 150 244C122 216 110 178 118 136C128 78 162 42 208 38Z")
    shades = (p("M96 236C186 372 330 440 580 380V520H80Z", k["ink"]) + p("M262 20C340 60 352 130 356 178C446 214 520 296 570 420L590 300L380 60Z", k["wing"])
              + p("M160 92C224 34 318 66 330 152C296 104 236 82 160 92Z", k["wing"]) + p("M190 68C250 44 304 74 318 124C286 90 244 72 190 68Z", k["wing2"]))
    wing = ("".join(p(blade(x, y, long, 46, a), mix(k["body"], k["wing2"], t)) for x, y, long, a, t in ((360, 338, 150, 58, .0), (384, 344, 172, 50, .25), (404, 340, 200, 43, .5), (420, 330, 228, 37, .25), (430, 314, 246, 32, .6)))
            + p("M290 208C378 190 470 238 516 322C508 340 494 348 476 346C470 364 452 372 434 366C424 382 404 386 388 376C374 386 354 382 344 368C306 324 286 266 290 208Z", k["wing"])
            + p("M296 212C368 198 436 230 474 292C468 308 454 314 438 310C430 324 412 328 398 320C386 330 368 328 358 316C322 286 300 250 296 212Z", k["wing2"]) + p("M306 214C362 206 412 230 442 270C400 246 356 232 308 234C304 226 304 218 306 214Z", k["sheen"]))
    bill = (p("M126 152C88 150 48 158 12 172C44 194 92 206 138 202Z", k["bill2"]) + p("M146 80C84 72 12 96 -20 180C-6 172 2 170 14 171C52 162 96 164 142 176Z", k["bill"])
            + p("M144 88C96 80 42 98 6 142C52 110 98 104 142 114Z", k["bill3"]) + p("M-20 180C-14 160 -4 144 8 132C4 150 8 162 14 171C2 170 -6 172 -20 180Z", k["bill2"])
            )
    bristles = p(blade(168, 100, 88, 26, 171), k["ink"]) + p(blade(160, 116, 64, 22, 177), k["body"]) + p("M116 160C126 172 128 186 122 204L150 210L160 150Z", k["body"])
    x, y = 180 + eye[0], 124 + eye[1]
    look = c(182, 124, 27, k["ink"]) + c(181, 124, 21, "#F8EDD6") + c(x - 4, y, 15.5, k["iris"]) + c(x - 5, y, 10.5, "#120E1A") + c(x - 10, y - 6, 4.6, "#FFFFFF") + p("M153 112C164 94 196 92 210 112C192 105 170 105 153 112Z", k["wing"])
    return tail + leg(372, 368) + leg(302, 292) + held + bill + lit(outline, k["body"], shades) + bristles + wing + look


PENCIL = (52, 178, -38)


def pencil(k):
    x, y, turn = PENCIL
    return g(box(-92, -9, 172, 18, k["pencil"]) + box(-92, 2, 172, 7, k["pencil2"]) + p("M-92 -9L-124 0L-92 9Z", k["cream"]) + p("M-113 -3L-124 0L-113 3Z", k["eye"]) + box(68, -9, 16, 18, k["metal2"]) + box(84, -9, 18, 18, k["mark"], 5), x, y, turn=turn)


def mark():
    """The raven's head in a circle, the bill breaking out of it."""
    x, y, r = 612, 520, 372
    ink, body, wing, wing2, sheen = "#231E35", "#231E35", "#3A3359", "#524980", "#7A70B0"

    def on(angle):
        a = math.radians(angle)
        return f"{x + r * math.cos(a):.1f} {y + r * math.sin(a):.1f}"
    # The neck ends on the ring itself, so nothing has to be clipped.
    head = (f"M640 206C782 200 868 300 876 436C880 500 900 548 {on(12)}A{r} {r} 0 0 1 {on(140)}C338 716 326 700 320 684C344 680 362 668 370 650"
            "C340 646 318 628 306 602C344 600 376 580 390 548C356 470 372 368 444 292C494 240 562 210 640 206Z")
    neck = p("M836 520C842 640 786 770 664 850C690 812 700 778 700 752C672 780 636 796 600 800C628 768 644 736 648 706C620 724 588 732 556 730C660 700 768 628 836 520Z", wing) + p("M834 556C834 650 800 736 730 800C746 764 750 732 746 706C726 726 704 738 678 744C750 700 802 640 834 556Z", wing2)
    crown = p("M500 286C670 186 838 276 854 452C800 344 690 280 500 286Z", wing) + p("M572 256C700 214 796 280 826 384C766 304 690 262 572 256Z", wing2) + p("M642 246C716 244 768 284 792 336C750 294 706 262 642 246Z", sheen)
    bill = (p("M420 470C300 464 180 480 72 512C168 562 300 584 420 556Z", "#443E5B") + p("M470 304C330 276 196 318 104 400C60 442 32 488 20 544C58 516 98 508 134 508C236 488 340 490 440 510Z", "#7D7698")
            + p("M464 318C334 294 220 326 124 416C226 354 340 344 452 366Z", "#A9A3C0") + p("M20 544C32 492 56 450 92 412C82 452 96 486 134 508C98 508 58 516 20 544Z", "#5B5476"))
    bristles = p(blade(500, 366, 206, 62, 171), ink) + p(blade(490, 404, 158, 52, 177), wing)
    look = c(548, 414, 72, ink) + c(546, 414, 58, "#F8EDD6") + c(534, 416, 43, "#7A4E2E") + c(530, 416, 29, "#120E1A") + c(515, 399, 13, "#FFFFFF") + p("M470 384C496 330 592 324 630 386C582 362 520 362 470 384Z", wing)
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="#E4E9CF" stroke="{ink}" stroke-width="28"/>' + bill + p(head, body) + neck + crown + bristles + look


# ---- The others. ----

def hare(k):
    """A mountain hare, black at the tips of its ears; sitting, facing left, 170 wide, on y=0."""
    tip = k["ink"]
    far = lit("M92 -188C74 -244 76 -302 98 -320C122 -302 128 -244 118 -188Z", k["hare2"], box(60, -330, 90, 42, tip))
    near = lit("M110 -186C104 -248 122 -304 148 -314C168 -290 160 -230 138 -180Z", k["hare"], p("M120 -190C116 -246 128 -276 143 -288C152 -262 146 -226 132 -186Z", mix(k["cream2"], "#D98C86", .45)) + p("M100 -330H190V-268C164 -290 138 -290 116 -276Z", tip))
    body = lit("M68 -108C94 -142 150 -134 180 -92C210 -48 208 0 178 0H56C44 -38 48 -82 68 -108Z", k["hare"], p("M120 -140C176 -120 206 -60 196 10H230V-150Z", k["hare3"]) + p("M54 10C48 -30 50 -74 70 -104C92 -92 100 -40 84 10Z", k["cream"]))
    thigh = p("M104 0C96 -52 122 -82 154 -80C186 -76 200 -44 194 0Z", k["hare2"]) + p("M84 -8C92 -22 150 -22 184 -12C194 -6 190 0 180 0H92C82 0 80 -4 84 -8Z", k["hare"])
    arm = p("M52 -78C64 -84 74 -74 72 -60L64 -4C62 3 40 4 38 -2C38 -8 46 -9 50 -11Z", k["hare"])
    head = lit("M46 -146C46 -188 84 -208 118 -202C152 -196 160 -158 144 -132C126 -104 86 -102 62 -112C50 -118 46 -130 46 -146Z", k["hare"], p("M66 -190C104 -216 160 -196 152 -140C140 -176 110 -190 66 -186Z", k["hare3"]) + p("M36 -140C54 -156 92 -150 96 -128C96 -108 70 -100 40 -104Z", k["cream"]))
    face = p("M38 -147C41 -153 53 -153 55 -148C54 -142 48 -139 45 -139C41 -141 38 -144 38 -147Z", k["eye"]) + line("M46 -138C48 -130 55 -127 63 -130", k["eye"], 2.6) + c(94, -162, 11, k["eye"]) + c(90, -166, 3.8, "#FFFFFF") + line("M82 -178C89 -183 100 -182 106 -175", k["hare2"], 3.4)
    return c(198, -32, 24, k["cream2"]) + c(194, -36, 21, k["cream"]) + far + near + body + thigh + arm + head + face


def fox(k):
    """Sitting and looking up, facing right, 230 wide, on y=0."""
    tail = lit("M72 0C8 2 -58 -32 -62 -96C-62 -130 -46 -150 -28 -158C-24 -114 -4 -86 64 -72Z", k["fox2"], p("M-50 -60C-30 -20 20 -12 70 -20V-90L-20 -120Z", k["fox"]) + p("M-80 -84C-62 -98 -52 -88 -42 -100C-32 -90 -22 -100 -8 -94V-180H-90Z", k["cream"]))
    body = lit("M58 0C32 -52 52 -130 104 -168L150 -150C176 -100 180 -46 174 0Z", k["fox"], p("M40 0C30 -60 60 -140 112 -170L128 -160C90 -120 74 -60 86 0Z", k["fox3"]) + p("M190 0C184 -50 178 -104 148 -156C128 -128 126 -92 138 -62C144 -40 142 -18 140 4Z", k["cream"]))
    thigh = p("M46 0C34 -48 64 -78 100 -74C134 -70 148 -36 140 0Z", k["fox2"]) + p("M52 -8C58 -22 122 -22 142 -12C150 -6 146 0 138 0H62C50 0 48 -4 52 -8Z", k["eye"])
    leg = p("M146 -62C160 -68 174 -58 174 -44L172 -12C184 -12 192 -6 190 0H146Z", k["eye"])
    head = (p("M-54 -28L-60 -108L6 -62Z", k["fox"]) + p("M-46 -48L-50 -86L-16 -62Z", k["eye"]) + p("M-6 -58L34 -110L50 -40Z", k["fox2"])
            + lit("M-60 -10C-58 -58 -8 -78 36 -58C58 -46 80 -20 116 -6C96 24 48 44 4 41C-36 38 -60 18 -60 -10Z", k["fox"], p("M-70 -30C-50 -80 20 -86 60 -44C30 -54 -30 -56 -60 -10Z", k["fox3"]) + p("M-34 52C-14 32 14 26 40 0C62 -16 92 -16 124 -8V60H-30Z", k["cream"]))
            + p("M100 -14C108 -19 122 -15 122 -6C121 1 112 5 107 3C100 0 96 -9 100 -14Z", k["eye"]) + line("M106 9C92 16 76 17 62 13", k["eye"], 3) + c(32, -25, 9.5, k["eye"]) + c(28.5, -28.5, 3.2, "#FFFFFF"))
    return tail + body + thigh + leg + g(head, 128, -196, .82, turn=-30)


def recorder(k):
    """A tape recorder, 300 wide, standing on y=0."""
    def reel(x, wound, turn):
        def gap(a):
            def at(r, off):
                b = math.radians(a + off)
                return f"{n(x + r * math.cos(b))} {n(-114 + r * math.sin(b))}"
            return f"M{at(17, -26)}L{at(37, -28)}A37 37 0 0 1 {at(37, 28)}L{at(17, 26)}A17 17 0 0 0 {at(17, -26)}Z"
        return c(x, -111, 48, k["box2"]) + c(x, -114, 48, k["metal"]) + p("".join(gap(turn + a) for a in (0, 120, 240)), mix(k["box2"], k["dark"], wound)) + c(x, -114, 8, k["reel"])
    keys = "".join(box(26 + i * 29, -40 + (5 if i == 1 else 0), 24, 24, k["mark"] if i == 0 else k["metal"], 5) for i in range(4))
    dial = box(126, -164, 48, 32, k["reel"], 6) + p("M131 -138A19 19 0 0 1 169 -138Z", k["cream"]) + line("M150 -139L159 -151", k["mark"], 3)
    return (line("M48 -176C52 -218 248 -218 252 -176", k["box2"], 15) + line("M52 -182C60 -214 240 -214 248 -182", k["box"], 7) + box(0, -180, 300, 180, k["box2"], 24) + box(0, -180, 300, 124, k["box"], 24) + box(0, -90, 300, 34, k["box"])
            + box(14, -168, 272, 102, k["box3"], 14) + reel(72, .55, 20) + reel(228, .25, 75) + dial + line("M112 -76H188", k["dark"], 4) + keys + c(256, -28, 16, k["metal2"]) + c(256, -30, 15, k["metal"]) + line("M256 -30L263 -38", k["mark"], 4) + box(150, -12, 84, 8, k["reel"], 4))


# ---- The land. ----

def spruce(k, x, y, high, tone="wood2"):
    w = high * .27
    tiers = "".join(f"M{n(x)} {n(y - high * a)}C{n(x + w * b * .3)} {n(y - high * (a - .16))} {n(x + w * b * .7)} {n(y - high * (d + .05))} {n(x + w * b)} {n(y - high * d)}Q{n(x)} {n(y - high * (d - .07))} {n(x - w * b)} {n(y - high * d)}C{n(x - w * b * .7)} {n(y - high * (d + .05))} {n(x - w * b * .3)} {n(y - high * (a - .16))} {n(x)} {n(y - high * a)}Z" for a, d, b in ((.72, .08, 1), (.88, .34, .76), (1, .6, .5)))
    return box(x - high * .03, y - high * .1, high * .06, high * .12, k["dark"]) + p(tiers, k[tone])


def layer(top, colour, foot, end=896):
    """A hill: its own colour along the ridge, going over into the air at its foot."""
    ink = fade((colour, 1), (foot, 1))
    return ink[0] + p(f"{top}V{end}H-20Z", ink[1])


def fell(k, peaks, base, light, shade, snow):
    """Each peak is (left foot, x, y, right foot): a side in the sun, a side in shade, and snow on some."""
    out = ""
    for left, x, y, right in peaks:
        h = base - y
        spine = f"L{x - 14} {n(y + h * .24)}L{x + 10} {n(y + h * .42)}L{x - 22} {n(y + h * .68)}L{x - 4} {base}"
        out += p(f"M{left} {base}L{x} {y}L{right} {base}Z", light) + p(f"M{x} {y}{spine}H{left}Z", shade)
        if snow:
            a, b = (x - left) / h, (right - x) / h
            out += p(f"M{x} {y}L{n(x + b * h * .34)} {n(y + h * .34)}L{n(x + b * h * .22)} {n(y + h * .31)}L{n(x + b * h * .15)} {n(y + h * .42)}L{x + 10} {n(y + h * .32)}L{x - 14} {n(y + h * .24)}Z", k["snow"])
            out += p(f"M{x} {y}L{x - 14} {n(y + h * .24)}L{x + 2} {n(y + h * .36)}L{n(x - a * h * .12)} {n(y + h * .3)}L{n(x - a * h * .2)} {n(y + h * .4)}L{n(x - a * h * .3)} {n(y + h * .3)}Z", k["snow2"])
    return out


def sky(k, sun, clouds):
    x, y = sun
    air = fade((k["sky"], 1), (k["sky2"], 1))
    out = air[0] + f'<rect width="1200" height="640" fill="{air[1]}"/>'
    if k is DAY:
        clouds = "".join(g(p("M-110 24C-134 24 -134 -8 -106 -8C-100 -34 -62 -40 -46 -20C-28 -50 24 -46 34 -12C58 -24 84 -10 82 8C106 4 112 24 92 24Z", k["cloud"]), cx, cy, s, more) for cx, cy, s, more in clouds)
        return out + glow(x, y, 210, k["sun"], .75) + c(x, y, 54, k["sun"]) + c(x + 5, y - 5, 44, k["sun2"]) + clouds
    veil, veil2 = fade(("#7E74C4", 0), ("#7FD6B4", .62)), fade(("#8F7BCB", 0), ("#6FB7C2", .5))
    lights = p("M-260 330C60 380 210 220 410 226C640 232 760 330 1010 170C880 150 760 80 640 60C460 30 300 40 200 70C40 110 -120 110 -260 80Z", veil[1]) + p("M170 200C380 100 560 176 730 150C860 130 940 80 1000 10C820 -60 560 -80 420 -40C300 0 220 90 170 200Z", veil2[1])
    stars = "".join(c(sx, sy, r, "#F4EFE0") for sx, sy, r in ((92, 70, 3), (188, 176, 2), (330, 60, 2), (468, 118, 3), (590, 46, 2), (668, 170, 2), (802, 78, 3), (880, 222, 2), (1164, 90, 2)))
    return (out + veil[0] + veil2[0] + '<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="20"/></filter><g filter="url(#soft)">' + lights + "</g>" + stars + glow(x, y, 190, k["sun"], .3)
            + lit(f"M{x - 52} {y}a52 52 0 1 0 104 0a52 52 0 1 0 -104 0Z", k["sun2"], c(x - 22, y + 20, 62, k["sun"]) + c(x - 14, y + 4, 11, "#DCCFAE") + c(x + 12, y + 24, 8, "#DCCFAE") + c(x + 16, y - 18, 6, "#E6DABB")))


NEAR = [(120, 372, 178, 640), (-150, 96, 318, 330), (700, 964, 232, 1230), (560, 700, 336, 860), (1060, 1206, 320, 1400)]


def land(k, sun, trees=((44, 548, 84), (92, 552, 62), (1010, 546, 70), (1056, 548, 96), (1104, 552, 66)), peaks=NEAR, clouds=((210, 120, 1.0, False), (700, 78, .62, True))):
    """Sky, two ranges, a wooded shore, the lake, the heath and the ground."""
    air = k["sky2"]
    out = sky(k, sun, clouds) + fell(k, [(-60, 214, 262, 470), (420, 566, 250, 760), (740, 846, 300, 980), (980, 1108, 244, 1300)], 560, k["far"], mix(k["far"], k["fell"], .45), False) + fell(k, peaks, 560, k["fell"], k["fell2"], True)
    out += layer("M-20 494C120 462 260 480 420 500C600 520 760 466 900 474C1030 480 1120 500 1220 482", k["wood"], mix(k["wood"], air, .35), 570) + "".join(spruce(k, *t) for t in trees)
    out += box(0, 548, 1200, 90, k["water"]) + line("M250 572H380M330 588H410M880 566H960M620 590H700", k["glint"], 4)
    out += layer("M-20 606C160 566 330 590 520 606C720 622 900 580 1220 596", k["heath"], k["heath2"], 740) + layer("M-20 704C200 668 420 700 640 690C880 678 1040 700 1220 676", k["ground"], mix(k["ground"], k["ground2"], .5))
    return out + layer("M-20 812C260 780 700 812 1220 776", k["ground2"], mix(k["ground2"], k["shade"], .35))


def tuft(k, x, y, s=1.0):
    return p("".join(blade(x, y, high * s, 9 * s, a, .4) for high, a in ((30, -122), (42, -98), (36, -74), (24, -50))), k["grass"])


def heather(k, spots):
    """Slender spikes of bells, the outer ones leaning."""
    out, stems = "", ((-40, 56, "mark2"), (36, 60, "mark2"), (-24, 84, "mark"), (20, 90, "mark"), (-3, 104, "mark"))
    for x, y, s in spots:
        plant = p("".join(blade(0, 0, h, 10, a, .4) for h, a in ((44, -150), (50, -128), (44, -52), (40, -30))), k["grass"])
        for dx, h, tone in stems:
            plant += line(f"M0 0Q{n(dx * .2)} {n(-h * .6)} {dx} {-h}", k["grass"], 4.5) + "".join(c(dx * t ** 1.6 + side * (1.1 - t) * 11, -h * t - (3 if side > 0 else 0), 9.5 - 7 * (t - .4), k[tone]) for t in (.46, .6, .74, .87) for side in (-1, 1)) + c(dx, -h, 4.6, k[tone])
        out += g(plant, x, y, s)
    return out


def rock(k, x, y, wide, high):
    """A boulder with a flat top; x is its middle and y the ground."""
    def at(a, b):
        return f"{n(x + a * wide)} {n(y - b * high)}"
    outline = f"M{at(-.5, 0)}C{at(-.54, .5)} {at(-.44, .94)} {at(-.28, .98)}L{at(.24, 1)}C{at(.42, .98)} {at(.54, .5)} {at(.5, 0)}Z"
    return e(x, y, wide * .56, high * .08, k["shade"]) + lit(outline, k["rock"], p(f"M{at(-.6, -.1)}V{n(y - high * 1.1)}L{at(-.34, .8)}C{at(-.2, .5)} {at(.1, .46)} {at(.6, .3)}V{n(y + 10)}Z", k["rock2"]) + p(f"M{at(-.6, -.1)}L{at(-.46, .24)}C{at(-.1, .1)} {at(.2, .2)} {at(.6, .06)}V{n(y + 10)}Z", k["rock3"]))


# ---- The scenes. ----

def scene_home(k):
    """The recorder writes on a long strip of paper, the raven corrects it, and the hare has the other end."""
    paper = (p("M388 822C400 860 430 886 486 886H956L950 870H480Z", k["shade"]) + p("M366 632H440L452 780C454 812 472 824 508 824H946L960 872H478C412 872 390 838 386 796Z", k["paper"]) + p("M366 632L386 796C390 838 412 872 478 872L486 860C434 856 410 832 406 796L392 632Z", k["paper2"])
             + line("M408 664H432M410 688H436M414 736H438M416 760H440M560 840H630M650 840H690M770 840H850M870 840H910M568 857H720M742 857H800M820 857H900", k["line"], 7) + line("M411 712H434M710 840H750", k["mark"], 7))
    return (land(k, (1010, 130)) + rock(k, 566, 814, 790, 222) + e(366, 640, 152, 9, k["rock3"]) + paper + g(recorder(k), 226, 640, .92) + e(762, 612, 78, 7, k["rock2"]) + g(raven(k, pencil(k)), 520, 232, .73)
            + e(1070, 872, 104, 11, k["shade"]) + p("M936 820L984 811L996 874L948 879Z", k["paper"]) + g(hare(k), 960, 872, .92) + e(994, 846, 17, 11, k["hare"], -16) + heather(k, [(96, 812, 1.15), (182, 866, .85)]) + tuft(k, 262, 826) + tuft(k, 1160, 800, .9) + tuft(k, 330, 884, .8))


def birch(k):
    trunk = lit("M144 858C164 780 158 560 176 200H198C196 560 200 780 220 858C196 850 168 850 144 858Z", k["birch"], p("M184 190C188 500 184 760 196 870H240V190Z", k["birch2"]) + "".join(p(f"M{x} {y}q{w / 2:g} -8 {w} 0q{-w / 2:g} 9 {-w} 0Z", k["bark"]) for x, y, w in ((150, 760, 34), (178, 676, 30), (154, 590, 26), (176, 500, 32), (156, 420, 24), (174, 350, 26))))
    limbs = p("M176 470C150 420 116 396 86 330L98 326C124 384 160 404 182 430ZM192 440C236 396 262 356 284 290L296 294C276 364 240 416 192 478Z", k["birch2"])

    def crown(x, y, r, tone):
        return "".join(c(x + r * .62 * math.cos(a), y + r * .5 * math.sin(a), r * .52, tone) for a in (i * math.tau / 7 + .3 for i in range(7))) + e(x, y, r * .8, r * .66, tone)
    leaves = "".join(p(blade(x, y, 20, 14, a, .5), k[f]) for x, y, a, f in ((330, 420, 60, "leaf"), (262, 520, 130, "leaf2"), (104, 610, 30, "leaf"), (88, 862, 5, "leaf"), (262, 880, 170, "leaf2")))
    return e(184, 858, 70, 9, k["shade"]) + trunk + limbs + crown(76, 300, 92, k["leaf2"]) + crown(288, 262, 92, k["leaf2"]) + crown(184, 160, 128, k["leaf2"]) + crown(66, 286, 74, k["leaf"]) + crown(296, 246, 72, k["leaf"]) + crown(196, 144, 108, k["leaf"]) + crown(222, 112, 58, k["leaf3"]) + crown(312, 226, 34, k["leaf3"]) + leaves


def storehouse(k):
    posts = "".join(p(f"M{x} 764H{x + 60}L{x + 72} 840H{x - 12}Z", k["rock"]) + p(f"M{x} 764H{x + 26}L{x + 18} 840H{x - 12}Z", k["rock2"]) + box(x - 20, 748, 100, 20, k["rock"], 9) + box(x - 20, 758, 100, 10, k["rock3"], 5) for x in (450, 650, 850))
    logs = box(446, 440, 468, 300, k["dark"])
    for i in range(6):
        y, out = 434 + i * 52, (i % 2) * 12
        left, wide = 428 - out, 504 + 2 * out
        logs += box(left, y, wide, 50, k["log2"], 24) + box(left, y, wide, 40, k["log"], 20) + "".join(e(x, y + 25, 19, 24, k["log3"]) + e(x, y + 25, 10, 13, k["log"]) for x in (left + 19, left + wide - 19))
    gable = lit("M430 456L680 322L930 456Z", k["log"], p("M430 460V300H680V460Z", k["log2"]) + line("".join(f"M{x} 300V460" for x in range(480, 900, 50)), k["dark"], 3, ' opacity=".6"')) + p("M446 446H914V482Q680 456 446 482Z", k["dark"], ' opacity=".4"')
    window = box(646, 380, 68, 56, k["log3"], 6) + box(655, 389, 50, 38, k["dark"], 3)
    door = (box(588, 500, 184, 250, k["log3"], 8) + box(604, 516, 152, 234, k["box2"], 4) + box(604, 516, 74, 234, k["box"], 4) + line("M641 520V748M679 520V748M717 520V748", k["dark"], 3, ' opacity=".7"') + line("M604 564H692M604 700H692", k["iron"], 11) + c(692, 564, 9, k["iron"]) + c(692, 700, 9, k["iron"])
            + line("M712 630V612a14 14 0 0 1 28 0V630", k["iron"], 7) + box(700, 626, 52, 48, k["pencil2"], 10) + box(700, 626, 52, 40, k["key"], 10) + c(726, 643, 7, k["eye"]) + p("M726 643L732 660H720Z", k["eye"]))
    steps = p("M584 850L598 806H762L776 850Z", k["rock2"]) + p("M590 822L598 802H762L770 822Z", k["rock"])
    roof = (p("M334 474L680 306L1026 474L1004 500L680 344L356 500Z", k["dark"]) + p("M338 466L680 298L1022 466L1010 482L680 322L350 482Z", k["log3"]) + p("M322 452C430 386 550 316 640 268Q680 250 720 268C810 316 930 386 1038 452L1026 470L680 302L334 470Z", k["turf2"])
            + p("M322 452C430 386 550 316 640 268Q680 250 720 268C810 316 930 386 1038 452C930 408 800 340 680 284C560 340 430 408 322 452Z", k["turf"]) + "".join(tuft(dict(k, grass=k["turf"]), x, y, .9) for x, y in ((408, 408), (520, 342), (840, 340), (948, 404))))
    return e(680, 848, 340, 18, k["shade"]) + p("M462 746H900V796Q680 780 462 796Z", k["dark"], ' opacity=".45"') + posts + logs + gable + window + door + steps + roof


def key(k):
    return (line("M-4 182V214", k["mark"], 8) + "".join(f'<circle cx="{x}" cy="{y}" r="10" fill="none" stroke="{k["key"]}" stroke-width="9"/>' for x, y in ((-4, 224), (-17, 242), (9, 242))) + line("M-4 254V326", k["key"], 12) + line("M-7 256V324", k["key2"], 4) + p("M0 292H26V306H16V312H26V328H0Z", k["key"]))


def scene_private(k):
    """A storehouse on posts, shut; the raven on the roof has the key."""
    return (land(k, (1050, 120), trees=((1056, 548, 96), (1104, 552, 66), (1150, 550, 82)), clouds=((450, 96, .7, False), (930, 236, .5, True))) + birch(k) + storehouse(k) + g(raven(k, key(k)), 556, 12, .49) + e(300, 870, 136, 12, k["shade"]) + g(fox(k), 226, 868, 1.0)
            + heather(k, [(1090, 838, 1.15), (1010, 876, .8)]) + tuft(k, 60, 830) + tuft(k, 448, 880, .8) + tuft(k, 940, 850, .9))


def stump(k, x, y, wide, high):
    return (e(x, y + high, wide * .72, 13, k["shade"]) + lit(f"M{x - wide / 2} {y}C{x - wide * .46} {y + high * .6} {x - wide * .54} {y + high * .8} {x - wide * .64} {y + high}H{x + wide * .64}C{x + wide * .54} {y + high * .8} {x + wide * .46} {y + high * .6} {x + wide / 2} {y}Z", k["log"], p(f"M{x - wide} {y}H{x - wide * .1}C{x - wide * .2} {y + high * .5} {x - wide * .1} {y + high * .8} {x - wide * .16} {y + high}H{x - wide}Z", k["log2"]))
            + e(x, y, wide / 2, wide * .1, k["log3"]) + e(x, y - 1, wide * .42, wide * .08, mix(k["log3"], k["cream"], .4)) + e(x, y - 1, wide * .22, wide * .04, k["log3"]))


def microphone(k, x, y):
    return e(x, y, 34, 6, k["shade"]) + line(f"M{x} {y - 40}V{y - 8}M{x - 22} {y}Q{x} {y - 18} {x + 22} {y}", k["iron"], 7) + box(x - 17, y - 104, 34, 52, k["metal2"], 17) + box(x - 5, y - 104, 22, 52, k["metal"], 11) + box(x - 20, y - 68, 40, 10, k["mark"], 4) + p(f"M{x - 15} {y - 58}H{x + 15}L{x + 8} {y - 34}H{x - 8}Z", k["iron"])


def scene_talk(k):
    """An interview: the fox asks, the hare tells, and the raven sits on the recorder and listens."""
    peaks = [(-160, 120, 300, 400), (200, 470, 214, 760), (640, 800, 330, 960), (820, 1060, 250, 1330)]
    return (land(k, (250, 130), trees=((40, 548, 92), (90, 552, 66), (770, 546, 60), (806, 548, 84)), peaks=peaks, clouds=((640, 96, .95, False), (860, 200, .55, True))) + g(birch(k), 940, 6, .98) + line("M676 744C730 770 700 852 750 852H800", k["iron"], 6) + stump(k, 560, 744, 270, 100) + e(560, 744, 112, 8, k["log2"]) + g(recorder(k), 452, 744, .72) + g(raven(k, eye=(0, 3)), 424, 356, .45)
            + e(290, 868, 160, 13, k["shade"]) + g(fox(k), 226, 866, 1.12) + microphone(k, 800, 852) + e(966, 868, 120, 12, k["shade"]) + g(hare(k), 860, 868, 1.12) + heather(k, [(66, 850, 1.05)]) + tuft(k, 130, 884, .8) + tuft(k, 660, 884, .9) + tuft(k, 1090, 886, .8))


def scene_film(k):
    """A film on a sheet between two poles, with its subtitle; the raven has the best seat."""
    x, y, w, h = 392, 196, 640, 380
    sea = y + 236
    film = (box(x, y, w, h, "#C5DBE0") + c(x + 520, y + 74, 34, "#F6DE97") + p(f"M{x} {sea}V{y + 150}L{x + 90} {y + 90}L{x + 180} {y + 160}L{x + 280} {y + 60}L{x + 410} {y + 180}L{x + 500} {y + 124}L{x + w} {y + 196}V{sea}Z", "#94A9B5") + p(f"M{x + 280} {y + 60}L{x + 324} {y + 100}L{x + 296} {y + 96}L{x + 276} {y + 112}L{x + 262} {y + 92}L{x + 236} {y + 104}Z", "#FAFBFA")
            + p(f"M{x} {sea}V{sea - 30}Q{x + 140} {sea - 52} {x + 300} {sea - 16}T{x + w} {sea - 30}V{sea}Z", "#5F7F76") + box(x, sea, w, h - 236, "#4F7C8C") + line(f"M{x + 40} {sea + 26}h90M{x + 520} {sea + 34}h80M{x + 80} {sea + 74}h50M{x + 540} {sea + 90}h60", "#86AEB9", 5))
    bx, by = x + 200, sea + 30
    boat = (line(f"M{bx + 166} {by - 80}c12 -20 -6 -28 10 -44c10 -12 24 -8 30 -20", "#F1EFE2", 13, ' opacity=".9"') + box(bx + 152, by - 80, 28, 44, "#A8453B") + box(bx + 152, by - 66, 28, 10, "#FFFDF6") + box(bx + 64, by - 42, 136, 34, "#FFFDF6", 5) + box(bx + 78, by - 74, 62, 34, "#FFFDF6", 5) + box(bx + 72, by - 80, 74, 9, "#8A5930", 4) + box(bx + 86, by - 64, 46, 15, "#3A5563", 3)
            + "".join(c(bx + 86 + i * 30, by - 24, 7, "#3A5563") for i in range(4)) + p(f"M{bx} {by - 10}H{bx + 240}L{bx + 216} {by + 34}H{bx + 36}Q{bx + 10} {by + 18} {bx} {by - 10}Z", "#8A3F3A") + p(f"M{bx} {by - 10}H{bx + 240}L{bx + 235} {by}H{bx + 4}Z", "#FFFDF6"))
    words = box(x + 150, y + h - 74, 340, 56, "#1C182B", 12) + line(f"M{x + 178} {y + h - 56}h62M{x + 258} {y + h - 56}h90M{x + 366} {y + h - 56}h96M{x + 216} {y + h - 36}h112M{x + 346} {y + h - 36}h78", "#FFFDF6", 8)
    sheet = p(f"M{x - 18} {y - 18}Q{x + w / 2} {y - 6} {x + w + 18} {y - 18}L{x + w + 12} {y + h + 22}Q{x + w / 2} {y + h + 32} {x - 12} {y + h + 22}Z", k["paper2"]) + p(f"M{x - 18} {y - 18}Q{x + w / 2} {y - 6} {x + w + 18} {y - 18}L{x + w + 14} {y + h + 12}Q{x + w / 2} {y + h + 22} {x - 14} {y + h + 12}Z", k["paper"])
    poles = "".join(box(px - 10, 150, 21, 612, k["log2"], 5) + box(px, 150, 11, 612, k["log"], 5) for px in (346, 1080)) + line(f"M346 178L{x - 14} {y - 14}M1080 178L{x + w + 14} {y - 14}M346 636L{x - 10} {y + h + 16}M1080 636L{x + w + 10} {y + h + 16}", k["cream2"], 5)
    beam = fade(("#FFF1BF", .55), ("#FFF1BF", .12), True)
    reels = "".join(c(px, 652, 36, k["metal"]) + "".join(c(px + 18 * math.cos(a), 652 + 18 * math.sin(a), 8, k["reel"]) for a in (.4, 2.5, 4.6)) + c(px, 652, 5, k["reel"]) for px in (136, 214))
    projector = reels + box(112, 688, 134, 74, k["box2"], 14) + box(112, 688, 134, 56, k["box"], 14) + box(244, 704, 24, 32, k["metal2"], 6) + box(262, 698, 10, 44, k["iron"], 4) + c(212, 718, 13, k["metal"]) + line("M134 712H170M134 726H170", k["dark"], 5)
    return (land(k, (170, 130), trees=((40, 548, 92), (92, 552, 70), (140, 550, 56), (1150, 550, 90)), clouds=((640, 80, .8, False),)) + poles + sheet + film + boat + words + beam[0] + p(f"M268 720L{x} {y}V{y + h}Z", beam[1]) + rock(k, 182, 862, 220, 102) + projector + e(566, 860, 140, 12, k["shade"]) + g(fox(k), 500, 858, .98)
            + e(884, 870, 108, 11, k["shade"]) + g(hare(k), 790, 870, 1.0) + g(raven(k, eye=(0, 4)), 996, 22, .247) + heather(k, [(1120, 858, 1.1), (1046, 880, .75)]) + tuft(k, 346, 780) + tuft(k, 420, 886, .8) + tuft(k, 52, 880, .9))


def scene_long(k):
    """A text as long as the way home: checked as far as the coloured edge goes."""
    way = [(610, 930, 150), (672, 850, 114), (806, 800, 88), (948, 758, 64), (924, 716, 46), (800, 690, 35), (724, 664, 26), (780, 640, 19), (880, 622, 13), (920, 606, 8)]

    def at(t):
        t = min(max(t, 0), .9999) * (len(way) - 1)
        i, f = int(t), t - int(t)
        a, b, c_, d = way[max(i - 1, 0)], way[i], way[i + 1], way[min(i + 2, len(way) - 1)]
        return [.5 * (2 * b[q] + (c_[q] - a[q]) * f + (2 * a[q] - 5 * b[q] + 4 * c_[q] - d[q]) * f * f + (3 * b[q] - a[q] - 3 * c_[q] + d[q]) * f ** 3) for q in range(3)]

    def strip(left, right, end=1.0, down=0.0):
        pts = [at(i / 70 * end) for i in range(71)]
        return "M" + "L".join(f"{n(x + s * w)} {n(y + down * w)}" for s, row in ((left, pts), (right, pts[::-1])) for x, y, w in row) + "Z"
    rows, t, i = "", .03, 0
    while t < .62:
        x, y, w = at(t)
        a, b, cc = ((-.6, -.1, .5), (-.6, .2, .66), (-.6, -.26, .34))[i % 3]
        gap = .12
        rows += f'<path stroke-width="{n(max(1.6, w * .07))}" d="M{n(x + a * w)} {n(y)}H{n(x + b * w)}M{n(x + (b + gap * 1.6) * w)} {n(y)}H{n(x + cc * w)}"/>'
        t += .021 if w > 70 else .027
        i += 1
    return (land(k, (930, 130), trees=((1010, 546, 70), (1056, 548, 96), (1104, 552, 66), (560, 548, 60))) + p(strip(-1.02, 1.1, 1, .14), k["shade"]) + p(strip(-1, 1), k["paper"]) + p(strip(.84, 1), k["paper2"]) + f'<g stroke="{k["line"]}" stroke-linecap="round">{rows}</g>' + p(strip(-1, -.82, .36), k["mark"])
            + rock(k, 300, 910, 430, 130) + e(334, 782, 84, 7, k["rock2"]) + g(raven(k, pencil(k), eye=(4, 2)), 74, 378, .78) + heather(k, [(1080, 878, 1.2), (1160, 806, .8)]) + tuft(k, 940, 868) + tuft(k, 1030, 736, .6))


def scene_books(k):
    """Indoors: the raven at the desk with the handbook open, and the weather outside."""
    dusk = k is EVENING
    wx, wy, ww, wh = 78, 92, 320, 350
    pane = f"M{wx} {wy}h{ww}v{wh}h{-ww}Z"
    window = (box(wx - 24, wy - 24, ww + 48, wh + 46, k["log3"], 8) + lit(pane, k["sky"], g(land(k, (930, 150), trees=((830, 548, 90), (884, 552, 66))), wx - 260, wy - 40, .56)) + box(wx + ww / 2 - 7, wy, 14, wh, k["log3"]) + box(wx, wy + wh / 2 - 7, ww, 14, k["log3"]) + box(wx - 38, wy + wh + 20, ww + 76, 22, k["log3"], 6) + box(wx - 38, wy + wh + 33, ww + 76, 9, k["log2"], 4))
    room = box(0, 0, 1200, 896, k["wall"]) + line("M0 150H1200M0 300H1200M0 450H1200M0 600H1200", k["wall2"], 4)
    shelf = ""
    for sy, row in ((214, ((40, 118, "fox2"), (30, 104, "mark"), (46, 122, "teal"), (30, 96, "pencil2"), (38, 116, "wing2"), (34, 104, "turf2"), (44, 120, "mark"))), (390, ((34, 100, "turf2"), (44, 120, "wing2"), (30, 108, "pencil2"), (40, 116, "teal"), (34, 98, "fox2")))):
        x = 812
        for w, high, tone in row:
            shelf += box(x, sy - high, w, high, k[tone], 4) + box(x, sy - high + 18, w, 8, mix(k[tone], "#FFFFFF", .35))
            x += w + 3
        shelf += box(786, sy, 340, 18, k["log3"], 5) + box(786, sy + 11, 340, 8, k["log2"], 4)
    shelf += p("M1034 390L1064 300Q1070 292 1078 298L1094 304L1066 390Z", k["mark"])
    desk = box(0, 704, 1200, 192, k["log"]) + box(0, 704, 1200, 16, k["log3"]) + box(0, 800, 1200, 96, mix(k["log"], k["log2"], .4))
    pile, y = "", 792
    for left, w, high, tone in ((566, 336, 46, "teal"), (586, 306, 40, "mark"), (572, 300, 46, "pencil2"), (604, 262, 38, "wing2")):
        y -= high
        pile += box(left, y, w, high, mix(k[tone], "#000000", .22), 8) + box(left, y, w, high - 8, k[tone], 8) + box(left + w - 30, y + 7, 31, high - 15, k["paper2"], 4) + box(left + 26, y, 9, high - 8, mix(k[tone], "#FFFFFF", .4))
    page = (e(330, 838, 246, 18, k["log2"]) + p("M96 826L128 742Q230 716 326 748Q424 716 526 742L560 826Q440 800 328 836Q214 800 96 826Z", k["mark2"]) + p("M108 816L138 736Q234 712 326 744L328 824Q214 792 108 816Z", k["paper2"]) + p("M548 816L516 736Q420 712 326 744L328 824Q440 792 548 816Z", k["paper"])
            + line("M170 752Q214 742 262 748M160 776Q204 766 236 768M366 750Q412 740 480 746M368 774Q400 764 432 762", k["line"], 7) + line("M454 763Q474 762 496 766", k["mark"], 7))
    mug = e(1012, 806, 66, 10, k["log2"]) + f'<path fill="none" stroke="{k["teal2"]}" stroke-width="14" d="M1044 738q38 -2 36 24t-42 20"/>' + lit("M960 716H1056L1048 792Q1046 804 1034 804H982Q970 804 968 792Z", k["teal"], box(940, 700, 44, 120, k["teal2"]) + line("M940 752l18 14l18 -14l18 14l18 -14l18 14l18 -14l18 14", k["paper"], 6)) + e(1008, 716, 48, 9, k["teal2"]) + e(1008, 718, 40, 6, k["dark"])
    steam = line("M994 692c-14 -18 14 -26 0 -46M1022 692c-14 -18 14 -26 0 -46", "#FFFFFF", 7, f' opacity="{.25 if dusk else .7}"')
    lamp = line("M500 0V170", k["iron"], 6) + p("M428 254Q434 174 500 168Q566 174 572 254Z", k["turf2"]) + p("M500 168Q566 174 572 254H514Q520 200 500 168Z", k["turf"]) + e(500, 254, 72, 11, "#FBE3A0" if dusk else k["cream"])
    light = glow(500, 300, 430, "#F9C765", .55) if dusk else ""
    return room + window + shelf + light + lamp + desk + e(738, 794, 186, 13, k["log2"]) + pile + g(raven(k, pencil(k), eye=(0, 4)), 514, y - 520 * .74, .74) + page + mug + steam


# ---- The landscapes behind the bands: 3840 wide, plain sky above, scenery along the bottom. ----

def bands():
    k = dict(snow="#7A72A0", snow2="#554D7B", grass="#231D37", dark="#231D37", trees="#2B2545", mark="#7D4A78", mark2="#5E3A64")
    back = [(-120, 120, 566, 420), (560, 800, 548, 1080), (1280, 1500, 570, 1760), (1900, 2160, 552, 2440), (2640, 2860, 562, 3120), (3300, 3560, 550, 3860)]
    front = [(220, 470, 498, 720), (900, 1190, 522, 1450), (1560, 1850, 484, 2130), (2300, 2560, 516, 2830), (2980, 3260, 492, 3520)]
    body = fell(k, back, 672, "#322C4E", "#2C2647", False) + fell(k, front, 672, "#443C66", "#373057", True) + p("M0 606C300 582 520 612 820 604C1200 592 1500 624 1900 604C2300 586 2700 618 3100 600C3400 590 3650 610 3840 598V672H0Z", k["trees"])
    body += "".join(spruce(k, x, y, high, "trees") for x, y, high in ((60, 606, 62), (108, 606, 84), (150, 606, 54), (760, 606, 70), (806, 606, 50), (1500, 616, 58), (1546, 618, 88), (1596, 616, 64), (2240, 602, 74), (2284, 602, 52), (2900, 610, 60), (2944, 608, 86), (3620, 606, 68), (3664, 606, 92), (3712, 606, 56)))
    body += p("M0 640C400 618 800 646 1240 634C1700 620 2100 650 2600 636C3100 622 3500 646 3840 630V672H0Z", "#4E3E63") + p("M0 660C500 644 1000 664 1600 654C2200 644 2800 666 3840 652V672H0Z", "#2C2542")
    save(os.path.join(IMG, "bg-fell.svg"), 3840, 672, body)
    for look, (a, b, d) in (("lichen", ("#D3DABA", "#C6CEA8", "#B4BF92")), ("lichen-dusk", ("#2B3027", "#333A2D", "#3E4736"))):
        k = dict(dark=b, wood2=b, grass=d)
        body = p("M0 566C260 520 520 540 820 572C1180 606 1500 530 1900 548C2300 566 2560 610 2960 574C3300 546 3600 540 3840 566V672H0Z", a) + "".join(spruce(k, x, y, high) for x, y, high in ((300, 616, 70), (344, 614, 96), (392, 616, 62), (1700, 612, 84), (1748, 612, 58), (3080, 618, 66), (3126, 616, 92)))
        save(os.path.join(IMG, f"bg-{look}.svg"), 3840, 672, body + p("M0 622C400 594 800 632 1240 616C1700 598 2100 640 2600 620C3100 600 3500 636 3840 612V672H0Z", b) + "".join(tuft(k, x, y, 1.1) for x, y in ((620, 640), (1330, 636), (2230, 646), (2720, 640), (3420, 640))))


SCENES = {"home": scene_home, "private": scene_private, "talk": scene_talk, "film": scene_film, "long": scene_long, "books": scene_books}

if __name__ == "__main__":
    save(ICON, 1024, 1024, mark())
    save(os.path.join(IMG, "ravn-mark.svg"), 1024, 1024, mark())
    for title, draw in SCENES.items():
        for when, k in (("day", DAY), ("evening", EVENING)):
            NAMES[0] = 0
            save(os.path.join(IMG, f"scene-{title}-{when}.svg"), 1200, 896, draw(k))
    bands()
