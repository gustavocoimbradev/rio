"""The drawings of the site: scenes of Rio de Janeiro, made of simple shapes, that move a little.

Each scene is one SVG. Who asks for less motion sees it still."""
import math
import random

NIGHT, DEEP, DUSK, CREAM, GOLD = "#1b1d4a", "#23265c", "#33367a", "#fbf6ec", "#f4bd57"
CODE = [GOLD, CREAM, "#c9a2ff", "#ffb08a", GOLD, "#8fe0b8"]
MOTION = """
@keyframes star{50%{opacity:.15}}
@keyframes move{to{transform:translateX(var(--by))}}
@keyframes line{0%,100%{transform:translateX(-9px);opacity:.95}50%{transform:translateX(11px);opacity:.5}}
@keyframes glow{50%{opacity:.62}}
@keyframes ride{0%,8%{transform:none}46%,58%{transform:translate(var(--x),var(--y))}96%,to{transform:none}}
@keyframes rock{0%,to{transform:rotate(-1.6deg)}50%{transform:translateY(4px) rotate(1.6deg)}}
@keyframes sway{0%,to{transform:rotate(-1.4deg)}50%{transform:rotate(1.8deg)}}
.star{animation:star 6.5s ease-in-out infinite}.move{animation:move linear infinite}.line{animation:line 5s ease-in-out infinite}
.glow{animation:glow 7s ease-in-out infinite}.ride{animation:ride 26s ease-in-out infinite}.rock{animation:rock 5s ease-in-out infinite}
.sway{animation:sway 7s ease-in-out infinite}.drift{animation:move 50s ease-in-out infinite alternate}
@media (prefers-reduced-motion:reduce){*{animation:none!important}}"""
REST = f"""<linearGradient id="sea" x2="0" y2="1"><stop stop-color="#a3658f"/><stop offset=".3" stop-color="#4f468b"/><stop offset="1" stop-color="{DEEP}"/></linearGradient>
<linearGradient id="sun" x2="0" y2="1"><stop stop-color="#ffe09a"/><stop offset="1" stop-color="#ff9d57"/></linearGradient>"""


def svg(w, h, body, horizon=1, fit="xMidYMax slice"):
    """The colors of the sky end at the horizon, a part of the height."""
    colors = [(0, "#15173f"), (.36, "#2f3079"), (.62, "#6d4a96"), (.84, "#cf6d86"), (1, "#f8ab6b")]
    sky = '<linearGradient id="sky" x2="0" y2="1">' + "".join(f'<stop offset="{a * horizon:.3f}" stop-color="{c}"/>' for a, c in colors) + "</linearGradient>"
    text = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" preserveAspectRatio="{fit}"><style>{MOTION}</style><defs>{sky}{REST}</defs>{body}</svg>\n'
    return "\n".join(l for l in text.split("\n") if l) + "\n"


def stars(r, w, h, n, groups=4):
    return "".join(f'<g class="star" fill="{CREAM}" style="animation-delay:-{g * 1.6:.1f}s">' + "".join(
        f'<circle cx="{r.randint(0, w)}" cy="{int(r.random() ** 1.4 * h)}" r="{r.choice([.9, 1.1, 1.4, 1.8])}"/>' for _ in range(n // groups)) + "</g>" for g in range(groups))


def sun(x, y, size, glow=1):
    rings = "".join(f'<circle cx="{x}" cy="{y}" r="{size * (1 + (k - 1) * glow):.0f}" fill="#ffb56e" opacity="{o}"/>' for k, o in [(3.3, .07), (2.45, .1), (1.7, .15)])
    return f'<g class="glow">{rings}</g><circle cx="{x}" cy="{y}" r="{size}" fill="url(#sun)"/>'


def cloud(x, y, w, seconds=50, by=60, o=.35):
    """Long and flat, with a few round tops."""
    h = w * .055
    tops = "".join(f'<ellipse cx="{x + w * a:.0f}" cy="{y - h * .3:.0f}" rx="{w * b:.0f}" ry="{h * c:.0f}"/>' for a, b, c in [(.3, .15, 1.5), (.5, .19, 2.3), (.7, .13, 1.3)])
    return f'<g class="drift" fill="#ffc9a8" opacity="{o}" style="--by:{by}px;animation-duration:{seconds}s"><rect x="{x}" y="{y - h:.0f}" width="{w}" height="{h * 1.6:.0f}" rx="{h * .8:.0f}"/>{tops}</g>'


def reflection(r, x, top, bottom, near=100, far=250):
    """The sun on the water, written like code: short words in the colors of rio's editor."""
    out, y, i = "", top + 9, 0
    while y < bottom:
        t = (y - top) / (bottom - top)
        h, spread, line = 3.2 + t * 6, near + t * (far - near), ""
        at, end = x - spread * r.uniform(.7, 1), x + spread * r.uniform(.6, 1)
        while at < end:
            w = min(r.uniform(.16, .5) * spread * .8, end - at)
            if w < h * 1.6:
                break
            line += f'<rect x="{at:.0f}" y="{y:.0f}" width="{w:.0f}" height="{h:.1f}" rx="{h / 2:.1f}" fill="{r.choice(CODE)}"/>'
            at += w + 7 + t * 9
        out += f'<g class="line" style="animation-delay:-{i * .63:.2f}s;animation-duration:{4.2 + i % 3 * .9:.1f}s">{line}</g>'
        y += h + 7 + t * 7
        i += 1
    return out


def wave(w, y, bottom, amp, period, color, seconds, o=1):
    n = int(w / period) + 3
    d = f"M{-period} {y}" + f"q{period / 4} {-amp} {period / 2} 0q{period / 4} {amp} {period / 2} 0" * n + f"V{bottom}H{-period}Z"
    return f'<path class="move" style="--by:{period}px;animation-duration:{seconds}s" d="{d}" fill="{color}" opacity="{o}"/>'


def christ(x, y, scale):
    """The Redeemer, with the base at (x, y). The light comes from his right."""
    robe = ("M-26 -13L-21.500 -13.800L-7.500 -14.400Q-3.400 -15.200 -2.300 -17.200H2.300Q3.400 -15.200 7.500 -14.400L21.500 -13.800L26 -13L26.200 -11.300L21.800 -10.800L20.200 -7"
            "Q13 -7.800 7.300 -4.300Q5.300 -1 5.300 6L6.900 22H-6.900L-5.300 6Q-5.300 -1 -7.300 -4.300Q-13 -7.800 -20.200 -7L-21.800 -10.800L-26.200 -11.300Z")
    return f'''<g transform="translate({x} {y}) scale({scale}) translate(0 -31)"><path d="M-7.500 22H7.500L8.600 31H-8.600Z" fill="#b99fae"/><path d="M0 22H7.500L8.600 31H0Z" fill="#94799a"/>
<path d="{robe}" fill="{CREAM}"/><path d="M1.600 -14.500L7.500 -14.400L21.500 -13.800L26 -13L26.200 -11.300L21.800 -10.800L20.200 -7Q13 -7.800 7.300 -4.300Q5.300 -1 5.300 6L6.900 22H1.200Q2.800 4 1.600 -14.500Z" fill="#dcb9b4"/>
<ellipse cy="-20.200" rx="2.700" ry="3.500" fill="{CREAM}"/><path d="M.6 -23.600A2.700 3.500 0 0 1 .6 -16.800Q1.900 -20 .6 -23.600Z" fill="#dcb9b4"/>
<path d="M-3.600 -11Q-1.600 -5 4.600 -1M-3.200 0Q-3.800 11 -3.900 21M-.6 2Q-.9 12 -.6 21M3 3Q3.600 12 4 21M-18.500 -12Q-13 -10.500 -8.500 -8M18.500 -12Q13 -10.500 8.500 -8" fill="none" stroke="#a98599" stroke-width=".6" stroke-linecap="round" opacity=".75"/></g>'''


def palm(x, y, h, lean, color=NIGHT, delay=0, flip=1):
    """A coconut tree with its foot at (x, y)."""
    tx, ty = x + lean, y - h
    k = h / 300
    trunk = f"M{x - 9 * k:.0f} {y}Q{x + lean * .1 - 5 * k:.0f} {y - h * .55:.0f} {tx - 3.5 * k:.0f} {ty}H{tx + 3.5 * k:.0f}Q{x + lean * .1 + 7 * k:.0f} {y - h * .5:.0f} {x + 10 * k:.0f} {y}Z"
    leaves = ""
    for angle, size in [(-172, 118), (-148, 132), (-118, 118), (-98, 96), (-76, 98), (-60, 118), (-30, 134), (-6, 118), (22, 92), (158, 92)]:
        a, s = math.radians(angle), size * k
        dx, dy = math.cos(a) * s, math.sin(a) * s * .62
        # A leaf goes up, bends, and its underside is cut like the teeth of a comb.
        ex, ey = dx, dy + s * .52
        cx, cy = dx * .62, dy - s * .12
        point = lambda t: ((1 - t) * t * 2 * cx + t * t * ex, (1 - t) * t * 2 * cy + t * t * ey)
        under = ""
        for i in range(9, 0, -1):
            px, py = point(i / 10)
            drop = s * .2 * math.sin(i / 10 * math.pi) + s * .05
            qx, qy = point(i / 10 - .05)
            under += f"L{px + dx * .05:.1f} {py + drop:.1f}L{qx:.1f} {qy + s * .025:.1f}"
        leaves += f"M0 0Q{cx:.1f} {cy:.1f} {ex:.1f} {ey:.1f}{under}Z"
    nuts = "".join(f'<circle cx="{a * k:.1f}" cy="{b * k:.1f}" r="{5.5 * k:.1f}"/>' for a, b in [(-6, 7), (4, 9), (0, 4)])
    return f'<g fill="{color}"><path d="{trunk}"/><g transform="translate({tx} {ty})"><g class="sway" style="animation-delay:-{delay}s"><path d="{leaves}"/>{nuts}</g></g></g>'


def boat(x, y, scale=1, by=150, seconds=60):
    return f'''<g class="drift" style="--by:{by}px;animation-duration:{seconds}s"><g transform="translate({x} {y}) scale({scale})"><g class="rock"><path d="M-3 -8V-80Q-34 -50 -44 -8Z" fill="{CREAM}"/><path d="M4 -8V-68Q28 -44 34 -8Z" fill="{GOLD}"/>
<path d="M-52 -2H46Q40 14 26 14H-34Q-46 12 -52 -2Z" fill="{NIGHT}"/><path d="M-49 2.500H43" stroke="#ff9d7a" stroke-width="2.500"/></g></g></g>'''


def birds(x, y, color=NIGHT, by=-260):
    wings = "".join(f'<path d="M{a} {b}q{s} {-s * .7:.1f} {s * 1.6:.1f} 0q{s * .6:.1f} {-s * .7:.1f} {s * 1.6:.1f} 0"/>' for a, b, s in [(0, 0, 10), (38, -20, 8), (68, 10, 7), (-34, -18, 7)])
    return f'<g class="drift" style="--by:{by}px;animation-duration:70s"><g transform="translate({x} {y})" fill="none" stroke="{color}" stroke-width="2.600" stroke-linecap="round" stroke-linejoin="round">{wings}</g></g>'


def city(r, x, end, ground, low, high, color=DUSK, lit=.5):
    """Buildings by the water, with some windows on."""
    walls, on = "", ["", "", ""]
    while x < end:
        w, h = r.randint(15, 34), r.randint(low, high)
        walls += f"M{x} {ground}V{ground - h}H{x + w}V{ground}Z"
        for a in range(x + 5, x + w - 4, 7):
            for b in range(ground - h + 7, ground - 5, 9):
                if r.random() < lit:
                    on[r.randrange(3)] += f"M{a} {b}h3v4h-3z"
        x += w + r.choice([0, 0, 3])
    return f'<path d="{walls}" fill="{color}"/>' + "".join(f'<path class="star" style="animation-delay:-{i * 2.3}s;animation-duration:{9 + i * 2}s" d="{d}" fill="#ffd77f"/>' for i, d in enumerate(on))


def promenade(w, y, h, dark=NIGHT, light="#efe4d6", period=160):
    """The waves of stone of the sidewalk of Copacabana."""
    band, amp, out, k = h / 2.6, h * .36, "", 0
    top = y - amp
    while top < y + h + amp:
        n = int(w / period) + 2
        up = f"q{period / 4} {-amp:.1f} {period / 2} 0q{period / 4} {amp:.1f} {period / 2} 0" * n
        back = f"q{-period / 4} {amp:.1f} {-period / 2} 0q{-period / 4} {-amp:.1f} {-period / 2} 0" * n
        out += f"M{-period / 2} {top:.1f}{up}v{band / 2:.1f}{back}Z"
        top += band
        k += 1
    return f'<svg x="0" y="{y}" width="{w}" height="{h}" viewBox="0 {y} {w} {h}"><rect y="{y}" width="{w}" height="{h}" fill="{light}"/><path d="{out}" fill="{dark}"/></svg>'


SUGARLOAF = "M-176 0C-172 -60 -158 -190 -92 -240C-62 -262 -20 -262 6 -234C56 -182 72 -66 80 0Z"
CORCOVADO = "M-330 0C-250 -14 -170 -56 -108 -112C-66 -150 -36 -178 -14 -186H16C34 -170 46 -118 72 -88C116 -40 210 -14 320 0Z"


def cable(x, y, dx, dy, color=NIGHT):
    return f'''<path d="M{x} {y}Q{x + dx * .5:.0f} {y + dy * .5 + 14:.0f} {x + dx} {y + dy}" fill="none" stroke="{color}" stroke-width="2"/><g class="ride" style="--x:{dx * .9:.0f}px;--y:{dy * .9 + 5:.0f}px"><path d="M{x} {y}v11" stroke="{color}" stroke-width="2.500"/>
<rect x="{x - 18}" y="{y + 10}" width="36" height="22" rx="8" fill="{GOLD}"/><path d="M{x - 13} {y + 15}h11v8h-11zM{x + 2} {y + 15}h11v8h-11z" fill="{color}"/></g>'''


def hero():
    """The bay at the end of the day, under the words of the home. Its top is as dark as what is over it.

    A phone shows the middle and its right."""
    r, w, h, sea, top = random.Random(5), 1600, 900, 690, 320
    far = f'<path d="M0 612C70 580 130 598 200 572C290 540 350 606 430 594C520 580 560 552 640 566C730 582 770 610 850 588C940 562 1010 600 1090 604C1180 608 1290 560 1390 584C1470 602 1540 578 1600 590V{sea}H0Z" fill="#a35d8f" opacity=".75"/>'
    mid = f'<path d="M0 650C80 624 160 640 240 648C360 660 470 640 560 650C660 662 700 672 800 {sea}H0ZM850 {sea}C930 664 1000 640 1080 640C1220 640 1330 620 1440 634C1500 642 1560 630 1600 622V{sea}Z" fill="#5f4689"/>'
    return svg(w, h - top, f'''<rect width="{w}" height="{h - top}" fill="url(#sky)"/>{stars(r, w, 190, 56)}<g transform="translate(0 {-top})">
{far}{sun(800, 640, 124, .58)}{cloud(1010, 520, 300, 56, 70)}{cloud(380, 556, 240, 44, -50, .3)}{cloud(700, 606, 210, 60, 40, .4)}{birds(1395, 452, by=70)}
{mid}{city(r, 560, 760, sea, 10, 34, DUSK)}{city(r, 1450, 1600, sea, 14, 46, DUSK)}
<g transform="translate(1235 {sea}) scale(1.05 .95)"><path d="{CORCOVADO}" fill="{DUSK}"/><path d="M16 -186C34 -170 46 -118 72 -88C116 -40 210 -14 320 0H60C40 -60 20 -120 4 -186Z" fill="{DEEP}" opacity=".75"/></g>
{christ(1236, sea - 176, 2.75)}
<g transform="translate(372 {sea})"><path d="M60 0C78 -36 112 -62 156 -62C208 -62 240 -34 276 0Z" fill="{DEEP}"/><path d="{SUGARLOAF}" fill="{NIGHT}"/><path d="M-6 -243C46 -186 62 -66 68 0H80C72 -66 56 -182 6 -234Z" fill="#f08a70" opacity=".5"/></g>
{cable(528, sea - 62, -156, -172)}
<rect y="{sea}" width="{w}" height="{h - sea}" fill="url(#sea)"/>{reflection(r, 800, sea, 806, 104, 210)}
{boat(1040, 762, .92, 90, 66)}{boat(560, 730, .5, -80, 80)}
{wave(w, 808, 860, 9, 160, "#3a397f", 17, .8)}{wave(w, 822, 870, 9, 200, "#e8d3cf", 23, .55)}{wave(w, 826, 870, 9, 200, "#8b6383", 23)}
<rect y="838" width="{w}" height="30" fill="#6f4d78"/>{promenade(w, 856, 44)}
{palm(70, 868, 330, 74, delay=1)}{palm(-6, 872, 250, 40, delay=4)}{palm(1536, 868, 340, -66, delay=2)}{palm(1612, 872, 240, -28, delay=5)}</g>''', .64)


def banner(body, horizon, w=1200, h=260):
    return svg(w, h, body, horizon, "xMidYMid slice")


def arches():
    """The Lapa Arches with the yellow tram."""
    r, w, h, ground = random.Random(3), 1200, 260, 226
    holes = lambda y, tall, wide: "".join(f"M{x} {y}V{y - tall}a{wide / 2} {wide / 2} 0 0 1 {wide} 0V{y}Z" for x in range(-30, 1230, 90))
    tram = f'''<g class="move" style="--by:1500px;animation-duration:32s"><g transform="translate(-190 70)"><path d="M0 0H124L118 -8H6Z" fill="{CREAM}"/><path d="M6 0H118V34H6Z" fill="{GOLD}"/><path d="M12 5h17v14h-17zM34 5h17v14h-17zM56 5h17v14h-17zM78 5h17v14h-17zM100 5h13v14h-13z" fill="{NIGHT}"/>
<path d="M6 25H118" stroke="{CREAM}" stroke-width="2.500"/><circle cx="32" cy="35" r="6" fill="{NIGHT}"/><circle cx="92" cy="35" r="6" fill="{NIGHT}"/></g></g>'''
    return banner(f'''<rect width="{w}" height="{h}" fill="url(#sky)"/>{stars(r, w, 90, 44)}{sun(880, 196, 62)}{cloud(180, 66, 210)}{cloud(960, 84, 180, 44, -50)}
{city(r, 0, w, ground, 34, 88, "#6b4a8c", .28)}{tram}
<path d="M0 104H{w}V{ground}H0Z{holes(158, 14, 54)}{holes(ground, 26, 54)}" fill="{CREAM}" fill-rule="evenodd"/><path d="M0 104H{w}v5H0zM0 164H{w}v4H0z" fill="#d8bfb5"/>
<rect y="{ground}" width="{w}" height="34" fill="{DEEP}"/>{promenade(w, 234, 26)}{palm(60, 238, 170, 26)}{palm(1150, 238, 180, -30, delay=3)}''', .87)


def houses():
    """A hill of colored houses, put together like the parts of an app."""
    r, w, h = random.Random(8), 1200, 260
    colors = ["#f4bd57", "#e8795f", "#4fa8a0", "#8f97ff", "#fbf6ec", "#d56f9b", "#5f86d8", "#f2a06b"]
    out, last = "", None
    for row in range(5):
        y, x = 262 - row * 38, 90 + row * 74 + r.randint(-14, 14)
        end = w - 60 - row * 128
        line = ""
        while x < end:
            bw, bh = r.randint(46, 80), 42 + r.randint(0, 14)
            c = r.choice([k for k in colors if k != last])
            last = c
            line += f'<path d="M{x} {y}V{y - bh}H{x + bw}V{y}Z" fill="{c}"/><path d="M{x + bw - 7} {y}V{y - bh}H{x + bw}V{y}Z" fill="{NIGHT}" opacity=".18"/><path d="M{x - 3} {y - bh}h{bw + 6}v5h-{bw + 6}z" fill="{NIGHT}" opacity=".55"/>'
            for k in range(2 if bw > 58 else 1):
                on = r.random() < .6
                line += f'<rect x="{x + 11 + k * 25}" y="{y - bh + 13}" width="13" height="14" rx="1.500" fill="{"#ffe9a8" if on else DEEP}"/>'
            if r.random() < .35:
                line += f'<path d="M{x + 10} {y - bh}v-12h20v12z" fill="#5b8fd9"/>'
            elif r.random() < .4:
                line += f'<path d="M{x + 22} {y - bh}v-20M{x + 14} {y - bh - 18}h16M{x + 17} {y - bh - 13}h10" stroke="{NIGHT}" stroke-width="2"/>'
            x += bw + r.choice([0, 2, 5])
        out = f"<g>{line}</g>" + out
    kite = lambda x, y, c, d: f'<g class="rock" style="animation-delay:-{d}s;animation-duration:{6 + d}s;transform-origin:{x}px {y + 150}px"><path d="M{x} {y - 17}L{x + 14} {y}L{x} {y + 19}L{x - 14} {y}Z" fill="{c}"/><path d="M{x} {y - 17}V{y + 19}M{x - 14} {y}H{x + 14}" stroke="{CREAM}" stroke-width="1.500"/><path d="M{x} {y + 19}q9 11 0 21t2 22" fill="none" stroke="{c}" stroke-width="2.500"/></g>'
    return banner(f'''<rect width="{w}" height="{h}" fill="url(#sky)"/>{stars(r, w, 80, 40)}{sun(1010, 170, 58)}{cloud(840, 74, 190)}
<path d="M0 {h}V190C120 150 190 120 330 92C470 60 560 40 650 58C780 84 900 150 1040 188C1110 206 1160 214 {w} 216V{h}Z" fill="#4a3f80"/>{out}{kite(150, 66, "#ff8f6b", 1)}{kite(1105, 62, "#8fe0b8", 3)}{kite(255, 40, GOLD, 2)}''', .8)


def beach():
    """The beach, with its umbrellas."""
    r, w, h = random.Random(4), 1200, 260
    def umbrella(x, y, k, a, b, d):
        p = "".join(f'<path d="M0 -62Q{x1} -58 {x1 * 1.18:.0f} -26H{x2 * 1.18:.0f}Q{x2} -58 0 -62Z" fill="{c}"/>' for x1, x2, c in [(-44, -26, a), (-26, -9, b), (-9, 9, a), (9, 26, b), (26, 44, a)])
        return f'<g transform="translate({x} {y}) scale({k})"><ellipse cx="14" cy="3" rx="46" ry="6" fill="{NIGHT}" opacity=".22"/><path d="M0 2V-60" stroke="{CREAM}" stroke-width="3.500"/><g class="sway" style="animation-delay:-{d}s">{p}</g><path d="M26 0l12 -16h22l8 16zM30 0v5M64 0v5" fill="{b}" stroke="{NIGHT}" stroke-width="2"/></g>'
    return banner(f'''<rect width="{w}" height="{h}" fill="url(#sky)"/>{stars(r, w, 70, 36)}{sun(420, 138, 52)}{cloud(560, 60, 200)}{cloud(60, 84, 170, 44, 40)}{birds(700, 74, by=-120)}
<path d="M640 146C700 138 760 116 800 82C826 60 850 50 868 60C890 74 900 96 920 98C938 78 958 66 980 74C1020 90 1050 130 1120 140C1150 144 1180 146 {w} 146Z" fill="{DUSK}"/><path d="M0 146C60 128 150 134 230 146Z" fill="#5f4689"/>
<rect y="146" width="{w}" height="60" fill="url(#sea)"/>{reflection(r, 420, 146, 184, 60, 110)}{boat(690, 170, .42, 70, 60)}{wave(w, 188, 240, 7, 170, "#f3ded6", 16, .7)}{wave(w, 193, 240, 7, 170, "#dba287", 16)}
<rect y="200" width="{w}" height="60" fill="#e0a988"/>{promenade(w, 238, 22, period=110)}
{umbrella(180, 226, .8, "#e8604c", CREAM, 1)}{umbrella(330, 214, .62, GOLD, "#3a3f86", 3)}{umbrella(610, 228, .86, "#2b9a87", CREAM, 2)}{umbrella(800, 214, .6, "#d56f9b", GOLD, 4)}{umbrella(960, 226, .78, "#5f86d8", CREAM, 1.5)}{palm(1130, 240, 190, -34, delay=2)}{palm(34, 240, 170, 22, delay=5)}''', .56)


def steps():
    """The Selaron Steps, with a different tile for each word."""
    r, w, h = random.Random(6), 1200, 260
    tiles, y = "", 246
    colors = ["#e8604c", GOLD, "#2b9a87", "#5f86d8", CREAM, "#c9a2ff", "#e8604c", "#f2a06b"]
    for i in range(9):
        half, th = 400 - i * 30, 21 - i * .9
        n = 22
        size = half * 2 / n
        for k in range(n):
            a, b = r.sample(colors, 2)
            x = 600 - half + k * size
            shape = r.choice([f"M{size / 2:.1f} 2L{size - 3:.1f} {th / 2:.1f}L{size / 2:.1f} {th - 2:.1f}L3 {th / 2:.1f}Z", f"M0 0H{size:.1f}L0 {th:.1f}Z", f"M{size * .25:.1f} {th * .25:.1f}h{size * .5:.1f}v{th * .5:.1f}h-{size * .5:.1f}z"])
            tiles += f'<g transform="translate({x:.1f} {y - th:.1f})"><path d="M0 0h{size - 1:.1f}v{th - 1:.1f}h-{size - 1:.1f}z" fill="{a}"/><path d="{shape}" fill="{b}"/></g>'
        tiles += f'<path d="M{600 - half} {y - th - 4:.1f}h{half * 2}v4h-{half * 2}z" fill="#f6d9c4"/>'
        y -= th + 4
    wall = lambda side: f'<path d="M{600 + side * 400} 260L{600 + side * 160} {y:.0f}V{y - 26:.0f}L{600 + side * 470} 190V260Z" fill="#b5404a"/><path d="M{600 + side * 160} {y - 26:.0f}L{600 + side * 470} 190v8L{600 + side * 160} {y - 18:.0f}Z" fill="{GOLD}"/>'
    def home(x, bw, bh, c):
        windows = "".join(f'<path d="M{x + 16 + k * 40} {262 - bh + 24 + j * 56}v-6a9 9 0 0 1 18 0v26h-18z" fill="{"#ffe09a" if r.random() < .6 else DEEP}"/>' for k in range((bw - 16) // 40) for j in range((bh - 20) // 56))
        return f'<path d="M{x} 262V{262 - bh}H{x + bw}V262Z" fill="{c}"/><path d="M{x - 4} {262 - bh}h{bw + 8}v7h-{bw + 8}z" fill="{CREAM}"/>{windows}'
    return banner(f'''<rect width="{w}" height="{h}" fill="url(#sky)"/>{stars(r, w, 90, 44)}{sun(600, 60, 46)}{cloud(330, 52, 150)}{cloud(760, 40, 170, 44, -40)}
{home(0, 96, 150, "#4fa8a0")}{home(100, 96, 176, "#e8795f")}{home(1010, 96, 170, GOLD)}{home(1110, 96, 146, "#8f97ff")}{home(204, 56, 128, "#5f86d8")}{home(944, 56, 132, "#d56f9b")}{wall(-1)}{wall(1)}{tiles}<rect y="247" width="{w}" height="13" fill="{DEEP}"/>{palm(236, 262, 178, -26, delay=1)}{palm(968, 262, 184, 26, delay=3)}''', .8)


def lost():
    """A boat alone, for the page that isn't there."""
    r, w, h = random.Random(9), 1200, 420
    return banner(f'''<rect width="{w}" height="{h}" fill="url(#sky)"/>{stars(r, w, 170, 80)}{sun(600, 262, 84)}{cloud(170, 130, 230)}{cloud(830, 100, 220, 44, -60)}
<path d="M0 262C90 240 170 246 260 262ZM980 262C1050 236 1130 236 {w} 246V262Z" fill="#5f4689"/><rect y="262" width="{w}" height="158" fill="url(#sea)"/>{reflection(r, 600, 262, 352, 90, 190)}{boat(560, 322, 1.25, 80, 40)}
{wave(w, 350, 430, 11, 170, "#3a397f", 15, .8)}{wave(w, 376, 430, 12, 210, DEEP, 19)}{wave(w, 402, 430, 11, 160, NIGHT, 13)}''', .62, w=w, h=h)


def skyline(dark):
    """The end of every page: the city as one shape, over the sidewalk."""
    w, h, g = 1600, 200, 172
    r, c, soft = random.Random(2), *(("#3b3f8c", "#2a2d5e") if dark else ("#5a5fae", "#c3c3e4"))
    holes = "".join(f"M{x} {g}V{g - 16}a11 11 0 0 1 22 0V{g}ZM{x} {g - 34}V{g - 40}a11 11 0 0 1 22 0V{g - 34}Z" for x in range(876, 1110, 34))
    return svg(w, h, f'''<path d="M0 {g}V104C90 84 170 92 260 106C380 124 460 92 560 98C700 106 760 126 880 112C1010 96 1120 74 1240 90C1380 108 1480 88 1600 96V{g}Z" fill="{soft}"/>
{city(r, 560, 860, g, 14, 54, c, .22)}{city(r, 1430, 1600, g, 16, 50, c, .22)}<g transform="translate(330 {g}) scale(.47)" fill="{c}"><path d="M60 0C78 -36 112 -62 156 -62C208 -62 240 -34 276 0Z"/><path d="{SUGARLOAF}"/></g>{cable(404, g - 29, -76, -80, c)}
<g transform="translate(1270 {g}) scale(.5 .48)"><path d="{CORCOVADO}" fill="{c}"/></g><g transform="translate(1270.500 {g - 88}) scale(1.25) translate(0 -31)" fill="{c}"><path d="M-26 -13L-7.500 -14.400Q-3.400 -15.200 -2.300 -17.200H2.300Q3.400 -15.200 7.500 -14.400L26 -13V-11L20.200 -7Q13 -7.800 7.300 -4.300Q5.300 -1 5.300 6L8 31H-8L-5.300 6Q-5.300 -1 -7.300 -4.300Q-13 -7.800 -20.200 -7L-26 -11Z"/><ellipse cy="-20.200" rx="2.700" ry="3.500"/></g>
<path d="M866 {g}V{g - 62}H1122V{g}Z{holes}" fill="{c}" fill-rule="evenodd"/>{palm(120, g + 4, 104, 18, c, 1)}{palm(166, g + 4, 78, 12, c, 3)}{palm(1392, g + 4, 100, -16, c, 2)}{palm(40, g + 4, 84, -10, c, 5)}
{promenade(w, g, 28, *(("#15173f", "#8d8aa8") if dark else (NIGHT, "#efe4d6")), period=100)}''', fit="xMidYMax slice")


ALL = {"hero.svg": hero, "arches.svg": arches, "houses.svg": houses, "beach.svg": beach, "steps.svg": steps, "lost.svg": lost,
       "skyline.svg": lambda: skyline(False), "skyline-dark.svg": lambda: skyline(True)}


def draw(folder):
    """Writes every scene in a folder."""
    folder.mkdir(parents=True, exist_ok=True)
    for name, make in ALL.items():
        (folder / name).write_text(make(), encoding="utf-8")
