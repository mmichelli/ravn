#!/usr/bin/env python3
"""Draws Ravn's pictures as SVG:  python3 web/draw.py

The app icon (packaging/no.michelli.Ravn.svg), the same mark for the site, two scenes by day and by
evening, and the landscapes behind the coloured bands.  The rules are Elg's (its docs/design-system.md):
flat shapes without outlines, animals and no people, no text, and one small joke.  The bird is drawn once
here and used everywhere.  Nothing is clipped or masked: some desktops draw a clipped area black."""
import math
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
IMG = os.path.join(HERE, "..", "site", "img")
ICON = os.path.join(HERE, "..", "packaging", "no.michelli.Ravn.svg")

DAY = dict(sky="#E6EAE3", sun="#F6E7B8", far="#B9C4C9", snow="#F7F9F8", mid="#94A5A3", hill="#8E7B9B", heath="#A9869F", ground="#C3C79B", ground2="#AEB585",
           rock="#9A9AA0", rock2="#7F7F89", lichen="#D5DAA5", feather="#2A2540", wing="#443C66", sheen="#5E5488", leg="#4A4560", beak="#5C5675", beak2="#443F5B",
           paper="#FFFDF6", line="#A5A2B0", mark="#8A3F74", box="#C98B4B", box2="#A56C35", metal="#E9E4D6", reel="#3A3450", wood="#A8703F", wood2="#8A5930", dark="#5A3A22",
           turf="#8FA060", turf2="#768A4B", birch="#F3F1EA", bark="#4B4650", leaf="#C9A93F", leaf2="#B08F2C", fox="#D8672F", fox2="#B9501F", cream="#FBEBD3", hare="#B98F68", hare2="#9A7350", pencil="#E2A62B", key="#C99A2E", shade="#8F9768")
EVENING = dict(DAY, sky="#2B2A47", sun="#EFE3C2", far="#454A6B", snow="#8F97B5", mid="#3B4160", hill="#4B3F64", heath="#5C4569", ground="#4A5050", ground2="#3C4245",
               rock="#6C6D80", rock2="#54556A", lichen="#A5AC82", feather="#15121F", wing="#3A3359", sheen="#5A5086", leg="#8B86A0", beak="#8A84A3", beak2="#6B6585",
               paper="#EFEBDD", line="#8D8A9C", mark="#A0508A", box="#B27A41", box2="#8C5B2C", metal="#CFCABC", reel="#2A253C", wood="#7A5236", wood2="#5F3F2A", dark="#38251A",
               turf="#5C6B45", turf2="#4A5838", birch="#C9C7CC", bark="#35313D", leaf="#9C8436", leaf2="#7F6B2B", shade="#343A3D")


def p(d, fill, more=""):
    return f'<path fill="{fill}" d="{d}"{more}/>'


def c(x, y, r, fill):
    return f'<circle cx="{x:g}" cy="{y:g}" r="{r:g}" fill="{fill}"/>'


def e(x, y, rx, ry, fill, turn=0):
    return f'<ellipse cx="{x:g}" cy="{y:g}" rx="{rx:g}" ry="{ry:g}" fill="{fill}"' + (f' transform="rotate({turn} {x:g} {y:g})"' if turn else "") + "/>"


def line(d, colour, wide):
    return f'<path fill="none" stroke="{colour}" stroke-width="{wide}" stroke-linecap="round" stroke-linejoin="round" d="{d}"/>'


def g(body, x=0, y=0, scale=1.0, flip=False, turn=0):
    return f'<g transform="translate({x:g} {y:g}) scale({-scale if flip else scale:g} {scale:g})' + (f' rotate({turn})' if turn else "") + f'">{body}</g>'


def save(path, wide, high, body):
    with open(path, "w") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {wide} {high}" width="{wide}" height="{high}">{body}</svg>\n')
    print(f"{os.path.relpath(path, os.path.join(HERE, '..'))}  {os.path.getsize(path) / 1024:.1f} kB")


# ---- The raven: heavy bill, shaggy throat, a wedge of a tail. ----

def raven(k, held=""):
    """Standing, facing left; its feet are at y=520, its bill ends at x=-20."""
    return (line("M300 430L292 512M292 514L256 518M292 514L300 520M292 514L326 518", k["leg"], 11) + line("M362 430L366 512M366 514L330 518M366 514L374 520M366 514L402 518", k["leg"], 11)
            + p("M452 330L640 470L596 474L618 506L560 496L566 524L470 462Z", k["feather"])
            + held
            + p("M126 158C92 154 52 158 14 172C48 192 92 198 128 194Z", k["beak2"])
            + p("M136 88C84 80 14 98 -20 178C-6 172 2 170 12 170C48 160 92 160 130 166Z", k["beak"])
            + p("M212 44C282 36 330 82 338 146C410 186 486 268 506 356C516 420 470 466 400 468C330 474 268 462 222 420"
                "L200 424L204 398L172 394L186 366L152 352L174 326L138 304L168 284L130 256L160 242C128 214 112 178 118 136C126 84 162 50 212 44Z", k["feather"])
            + p("M300 214C390 214 484 296 548 428L508 420L520 450L470 434L474 458L424 432C346 398 292 318 300 214Z", k["wing"])
            + line("M340 268C372 318 408 356 456 384M328 312C350 352 380 384 416 402", k["sheen"], 7)
            + p("M206 60C246 56 282 74 298 106C272 88 240 80 200 84Z", k["wing"])
            + c(176, 122, 17, "#FBF3DF") + c(172, 123, 10, "#1B1726") + c(168, 118, 3.6, "#FFFFFF"))


def mark():
    """The raven's head in a circle, the bill breaking out of it."""
    x, y, r = 612, 520, 372

    def on(angle):
        a = math.radians(angle)
        return f"{x + r * math.cos(a):.1f} {y + r * math.sin(a):.1f}"
    # The neck ends on the ring itself, so nothing has to be clipped.
    head = (f"M640 214C776 206 866 304 876 440C880 500 900 548 {on(12)}A{r} {r} 0 0 1 {on(137)}"
            "L396 698L318 682L384 628L330 592C366 570 386 546 390 516C366 452 380 368 444 298C494 246 562 218 640 214Z")
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="#E4E9CF" stroke="#231E35" stroke-width="28"/>'
            + p("M410 476C300 470 180 484 74 516C170 556 300 570 412 552Z", "#5B5476")
            + p("M452 312C330 286 196 328 104 408C62 446 34 490 22 540C60 516 98 508 130 506C230 486 330 486 430 500Z", "#7D7698")
            + p(head, "#231E35")
            + p("M600 250C712 238 800 306 822 412C764 332 676 294 552 300Z", "#4B4274")
            + p("M838 560C800 660 730 740 640 790L664 730L596 752L640 686L584 690C690 660 780 610 838 560Z", "#4B4274")
            + c(540, 412, 56, "#FBF3DF") + c(524, 416, 35, "#15111F") + c(511, 401, 12, "#FFFFFF"))


# ---- The rest of the fell. ----

def recorder(k):
    """A tape recorder, 300 wide, standing on y=0."""
    def reel(x):
        return c(x, -104, 50, k["metal"]) + c(x, -104, 40, k["reel"]) + c(x, -104, 13, k["metal"]) + "".join(c(x + 25 * math.cos(a), -104 + 25 * math.sin(a), 7, k["metal"]) for a in (.5, 2.6, 4.7))
    return (line("M40 -176C44 -218 256 -218 260 -176", k["box2"], 14) + f'<rect y="-180" width="300" height="180" rx="22" fill="{k["box"]}"/><rect y="-46" width="300" height="46" rx="18" fill="{k["box2"]}"/>'
            + reel(84) + reel(216) + "".join(f'<rect x="{x}" y="-34" width="28" height="18" rx="5" fill="{k["metal"]}"/>' for x in (38, 74, 110)) + c(250, -25, 11, k["mark"]))


def hare(k):
    """Sitting, facing left, 170 wide, on y=0."""
    return (p("M92 -196C74 -250 78 -306 98 -318C122 -300 126 -246 116 -192Z", k["hare2"]) + p("M112 -192C108 -250 124 -304 146 -312C164 -288 156 -232 138 -186Z", k["hare"])
            + p("M118 -200C116 -246 126 -282 141 -292C150 -270 144 -230 132 -194Z", k["cream"]) + c(196, -34, 24, k["cream"])
            + p("M70 -110C96 -140 150 -132 178 -92C206 -50 204 -4 176 0L56 0C48 -40 52 -82 70 -110Z", k["hare"]) + e(146, -40, 46, 40, k["hare2"]) + e(132, -8, 54, 12, k["hare"])
            + p("M56 0C50 -34 52 -70 66 -100C88 -92 94 -40 82 0Z", k["cream"])
            + p("M50 -150C52 -188 84 -206 116 -200C148 -194 156 -160 142 -134C126 -108 84 -104 64 -120C52 -128 48 -138 50 -150Z", k["hare"])
            + p("M50 -146C40 -132 48 -114 70 -114C90 -114 96 -132 84 -142C74 -150 58 -154 50 -146Z", k["cream"]) + e(47, -143, 7, 5, k["dark"]) + c(92, -162, 9, "#2A1D16") + c(89, -165, 3, "#FFFFFF"))


def fox(k):
    """Sitting and looking up, facing right, 230 wide, on y=0."""
    return (p("M70 -8C10 -6 -52 -34 -58 -96C-60 -128 -44 -146 -30 -152C-26 -112 -2 -84 62 -72Z", k["fox2"]) + p("M-58 -96C-60 -128 -44 -146 -30 -152C-28 -134 -22 -118 -12 -106C-26 -106 -44 -106 -58 -96Z", k["cream"])
            + p("M60 0C34 -50 52 -128 104 -168L150 -150C174 -100 176 -46 172 0Z", k["fox"]) + p("M172 0C176 -46 174 -100 150 -150C136 -124 132 -88 142 -56C148 -36 146 -14 146 0Z", k["cream"])
            + e(92, -34, 48, 36, k["fox2"]) + e(98, -8, 50, 11, k["fox"]) + e(166, -8, 22, 10, k["dark"])
            + g(p("M-52 -30L-58 -104L0 -62Z", k["fox"]) + p("M-46 -48L-48 -84L-20 -62Z", k["dark"]) + p("M-4 -58L32 -104L46 -42Z", k["fox2"])
                + p("M-58 -10C-56 -56 -8 -76 36 -56C56 -44 78 -18 112 -4C92 22 48 42 4 40C-36 38 -58 18 -58 -10Z", k["fox"]) + p("M112 -4C92 22 48 42 4 40C-14 39 -28 34 -38 26C-2 22 24 8 44 -8C66 -14 90 -12 112 -4Z", k["cream"])
                + c(110, -5, 9, "#2A1D16") + c(32, -24, 9, "#2A1D16") + c(29, -27, 3, "#FFFFFF"), 128, -196, .82, turn=-30))


def sky(k, seed):
    r = random.Random(seed)
    stars = "".join(c(r.uniform(30, 1170), r.uniform(20, 300), r.choice((1.8, 2.6, 3.4)), "#E9E4F2") for _ in range(38)) if k is EVENING else ""
    return f'<rect width="1200" height="896" fill="{k["sky"]}"/>' + stars


def fells(k):
    return (p("M0 420L130 300L230 356L380 196L520 330L640 262L800 392L960 236L1100 344L1200 290V640H0Z", k["far"])
            + p("M380 196L462 275L428 268L402 300L374 262L336 284L326 254Z", k["snow"]) + p("M960 236L1036 295L1000 292L968 322L944 284L902 296Z", k["snow"]) + p("M130 300L176 326L140 330L112 346L98 330Z", k["snow"])
            + p("M0 500C160 420 300 470 460 452C640 430 760 500 900 460C1020 424 1120 440 1200 470V700H0Z", k["mid"])
            + p("M0 566C180 500 360 560 560 530C780 496 960 560 1200 520V760H0Z", k["hill"]))


def heather(k, spots):
    out = ""
    for x, y, s in spots:
        stems = "".join(line(f"M0 0L{dx} {-h}", k["turf2"], 5) + e(dx * 1.05, -h - 4, 8, 20, k["mark"], dx / 1.6) + e(dx * .8, -h * .62, 7, 13, k["heath"], dx / 1.6) for dx, h in ((-34, 50), (-15, 72), (5, 60), (26, 76), (42, 46)))
        out += g(stems, x, y, s)
    return out


def rolling_paper(k):
    """From the recorder over the edge of the rock, along the ground, to the hare."""
    def lines(pts, colour):
        return "".join(line(f"M{a} {b}L{x} {y}", colour, 7) for a, b, x, y in pts)

    return (p("M366 630L440 630L452 780C452 812 470 824 506 824L944 824L962 872L476 872C410 872 388 840 384 796Z", k["paper"])
            + p("M366 630L384 796C388 840 410 872 476 872L480 862C430 858 408 836 404 796L390 630Z", k["line"], ' opacity=".35"')
            + lines([(404, 660, 430, 660), (404, 684, 434, 684), (408, 734, 438, 734), (412, 758, 440, 758), (530, 840, 600, 840), (620, 840, 660, 840), (740, 840, 830, 840), (850, 840, 900, 840), (536, 858, 700, 858), (724, 858, 776, 858), (796, 858, 916, 858)], k["line"])
            + lines([(406, 709, 436, 709), (680, 840, 720, 840)], k["mark"]))


def scene_home(k):
    pencil = g(f'<rect x="-92" y="-9" width="184" height="18" rx="3" fill="{k["pencil"]}"/><path fill="{k["cream"]}" d="M-92 -9L-122 0L-92 9Z"/><path fill="#2A1D16" d="M-112 -3L-122 0L-112 3Z"/><rect x="80" y="-9" width="20" height="18" rx="4" fill="{k["mark"]}"/>', 52, 176, turn=-38)
    rock = (p("M176 740C168 660 214 604 300 596L780 590C880 596 934 650 948 742C956 790 930 812 880 812H240C196 812 180 790 176 740Z", k["rock"])
            + p("M176 740C174 700 186 662 216 634C222 700 300 742 420 744C600 750 800 760 944 716C958 786 930 812 880 812H240C196 812 180 790 176 740Z", k["rock2"])
            + e(690, 652, 62, 17, k["lichen"]) + e(752, 676, 28, 9, k["lichen"]) + e(258, 700, 30, 11, k["lichen"]) + e(850, 744, 40, 12, k["lichen"]) + e(556, 786, 44, 11, k["lichen"]))
    return (sky(k, 5) + c(1010, 130, 56, k["sun"]) + fells(k) + p("M0 690C220 640 420 700 640 676C880 650 1040 690 1200 660V896H0Z", k["ground"]) + p("M0 800C260 776 700 806 1200 770V896H0Z", k["ground2"])
            + e(560, 812, 440, 22, k["shade"]) + rock + rolling_paper(k) + g(recorder(k), 226, 640, .92)
            + g(raven(k, pencil), 520, 232, .73) + e(1078, 872, 90, 12, k["shade"]) + g(hare(k), 960, 872, .92)
            + p("M936 818L980 812L992 874L946 878Z", k["paper"]) + e(990, 846, 17, 11, k["hare"], -20)
            + heather(k, [(88, 800, 1.1), (168, 862, .9), (1130, 760, .9)]))


def scene_private(k):
    """A storehouse on posts, shut; the raven on the roof has the key."""
    key = line("M-4 180L-4 212", k["key"], 9) + f'<circle cx="-4" cy="232" r="19" fill="none" stroke="{k["key"]}" stroke-width="10"/>' + line("M-4 252L-4 312M-4 308L20 308M-4 288L16 288", k["key"], 10)
    logs = "".join(f'<rect x="{428 - (i % 2) * 10}" y="{430 + i * 46}" width="{504 + (i % 2) * 20}" height="44" rx="20" fill="{k["wood"] if i % 2 else k["wood2"]}"/>' for i in range(7))
    posts = "".join(p(f"M{x} 764L{x + 60} 764L{x + 72} 838L{x - 12} 838Z", k["rock2"]) + f'<rect x="{x - 18}" y="750" width="96" height="20" rx="8" fill="{k["rock"]}"/>' for x in (450, 650, 850))
    door = (f'<rect x="596" y="506" width="168" height="246" rx="6" fill="{k["dark"]}"/><rect x="608" y="518" width="144" height="234" fill="{k["box2"]}"/>'
            + "".join(line(f"M{x} 522V748", k["dark"], 3) for x in (644, 680, 716)) + line("M612 566H690M612 700H690", k["reel"], 10)
            + f'<rect x="706" y="620" width="36" height="46" rx="6" fill="{k["key"]}"/>' + c(724, 638, 6, "#2A1D16") + line("M724 640V652", "#2A1D16", 5))
    roof = p("M340 452L640 296H716L1020 452L994 486L680 330L366 486Z", k["dark"]) + p("M356 440C420 390 540 316 640 276C664 268 694 268 716 276C820 316 940 390 1004 440L1024 462L680 304L336 462Z", k["turf"]) + p("M336 462L680 304L1024 462L1008 474L680 322L352 474Z", k["turf2"])
    gable = p("M430 452L680 326L930 452Z", k["wood2"]) + line("M470 440H890M548 400H812M620 362H740", k["wood"], 6)
    tufts = "".join(line(f"M{x} {y}l-8 -26M{x} {y}l2 -32M{x} {y}l12 -24", k["turf2"], 5) for x, y in ((424, 402), (500, 354), (880, 364), (952, 412)))
    birch = (line("M170 850C182 640 160 420 186 190", k["birch"], 40) + line("M182 420C230 370 262 340 282 290M172 520C130 470 104 450 82 400M184 300C160 250 140 230 128 196", k["birch"], 15)
             + "".join(line(f"M{x} {y}h{w}", k["bark"], 8) for x, y, w in ((158, 760, 18), (176, 700, 14), (158, 620, 20), (170, 540, 14), (156, 450, 16), (172, 360, 14)))
             + "".join(e(x, y, rx, ry, k[f]) for x, y, rx, ry, f in ((186, 150, 120, 92, "leaf"), (84, 262, 92, 74, "leaf2"), (290, 250, 88, 72, "leaf2"), (74, 380, 68, 54, "leaf"), (190, 250, 84, 62, "leaf"))))
    return (sky(k, 9) + c(1040, 120, 54, k["sun"]) + fells(k) + p("M0 700C240 660 520 700 720 684C920 668 1060 690 1200 670V896H0Z", k["ground"]) + p("M0 830C300 800 760 830 1200 796V896H0Z", k["ground2"])
            + birch + e(680, 842, 340, 20, k["shade"]) + posts + f'<rect x="450" y="440" width="460" height="300" fill="{k["dark"]}"/>' + logs + gable + door + roof + tufts + g(raven(k, key), 560, 4, .56) + e(306, 868, 130, 14, k["shade"]) + g(fox(k), 226, 868, 1.0)
            + heather(k, [(1096, 838, 1.1), (1020, 872, .8), (76, 872, .9)]))


# ---- The landscapes behind the bands: 3840 wide, plain sky above, scenery along the bottom. ----

def ridge(r, high, low, step, colour, jag=False):
    x, d = -60.0, f"M-60 672L-60 {672 - low:.0f}"
    while x < 3900:
        nx, y = x + step * r.uniform(.6, 1.4), 672 - r.uniform(low, high)
        d += f"L{nx:.0f} {y:.0f}" if jag else f"S{x + (nx - x) * .5:.0f} {y:.0f} {nx:.0f} {y:.0f}"
        x = nx
    return p(d + "L3900 672Z", colour)


def bands():
    r = random.Random(12)
    save(os.path.join(IMG, "bg-fell.svg"), 3840, 672, ridge(r, 200, 80, 150, "#3A3257", True) + ridge(r, 116, 60, 240, "#4E3E63") + ridge(r, 60, 24, 280, "#2C2542"))
    for name, colours in (("lichen", ("#D3DABA", "#C6CEA8")), ("lichen-dusk", ("#2B3027", "#333A2D"))):
        r = random.Random(4)
        save(os.path.join(IMG, f"bg-{name}.svg"), 3840, 672, ridge(r, 140, 60, 280, colours[0]) + ridge(r, 80, 24, 220, colours[1]))


if __name__ == "__main__":
    save(ICON, 1024, 1024, mark())
    save(os.path.join(IMG, "ravn-mark.svg"), 1024, 1024, mark())
    for name, draw in (("home", scene_home), ("private", scene_private)):
        for when, k in (("day", DAY), ("evening", EVENING)):
            save(os.path.join(IMG, f"scene-{name}-{when}.svg"), 1200, 896, draw(k))
    bands()
