"""Colour themes for Mosaik. Same roles as graphite.G; gold always means 'achievement unlocked'."""
GRAPHITE = dict(scheme="dark", win="#161514", now="#111010", surf="#1d1c1a", surf2="#262422", line="#2d2b28", line2="#3a3733",
                text="#eeebe6", text2="#b1aba2", muted="#948e85", gold="#e8b54a", goldtext="#e8b54a", locked="#24221f", lockedline="#322f2b",
                ink="#eeebe6", inkt="#161514", live="#6fcf8a", warn="#f0a75a", warnbg="#2a2116", warnline="#5a4322",
                err="#ff8f7f", errbg="#2c1916", errline="#5e2b25", off="#948e85", stale="#856c3a",
                hover="#2f2c29", prihover="#ffffff", capfg="#e6e3de")

PAPER = dict(scheme="light", win="#f8f6f1", now="#efebe3", surf="#ffffff", surf2="#f3f0ea", line="#e2ddd3", line2="#cdc6b9",
             text="#1d1b17", text2="#57524a", muted="#6b655b", gold="#a87300", goldtext="#8a5c00", locked="#e4dfd5", lockedline="#d2cbbf",
             ink="#1d1b17", inkt="#f8f6f1", live="#1e7a3d", warn="#9a5200", warnbg="#fbf0e1", warnline="#e9cda3",
             err="#b42318", errbg="#fdece9", errline="#eebfb8", off="#7a7468", stale="#857a66",
             hover="#e8e4dc", prihover="#000000", capfg="#1d1b17")

MOSS = dict(scheme="dark", win="#121811", now="#0c110b", surf="#182218", surf2="#212d20", line="#263225", line2="#344333",
            text="#ebf0e6", text2="#aab7a2", muted="#8d9a85", gold="#e8b54a", goldtext="#e8b54a", locked="#1c271b", lockedline="#2a3729",
            ink="#ebf0e6", inkt="#121811", live="#86d69a", warn="#f0a75a", warnbg="#2a2416", warnline="#5a4a22",
            err="#ff8f7f", errbg="#2c1a16", errline="#5e2d25", off="#8d9a85", stale="#857038",
            hover="#2a3829", prihover="#ffffff", capfg="#e4e9df")

COAL = dict(scheme="dark", win="#0b0b0b", now="#000000", surf="#131313", surf2="#1d1d1d", line="#232323", line2="#333333",
            text="#f5f5f5", text2="#ababab", muted="#8f8f8f", gold="#f2bb44", goldtext="#f2bb44", locked="#1a1a1a", lockedline="#2a2a2a",
            ink="#f5f5f5", inkt="#0b0b0b", live="#74d68f", warn="#f5ac5e", warnbg="#2a2014", warnline="#5c4520",
            err="#ff8f7f", errbg="#2a1614", errline="#5c2924", off="#8f8f8f", stale="#836a36",
            hover="#262626", prihover="#ffffff", capfg="#ececec")

# RetroAchievements' classic dark scheme (RAWeb resources/css/theme.css, progress.css): grey boxes, blue text, gold for hardcore.
# Gold stays "unlocked" here too; RA's gold links become blue. "head" colours the h2 headings (other themes use text2).
RA = dict(scheme="dark", win="#1a1a1a", now="#161616", surf="#232323", surf2="#2a2a2a", line="#303030", line2="#5a5a5a",
          text="#2c97fa", text2="#9a9a9a", head="#2c97fa", muted="#8c8c8c", gold="#cc9900", goldtext="#cc9900", locked="#2a2a2a", lockedline="#363636",
          ink="#2c97fa", inkt="#1a1a1a", live="#4ade80", warn="#fb923c", warnbg="#2a1f12", warnline="#5c4019",
          err="#f87171", errbg="#2b1717", errline="#5c2626", off="#8a8a8a", stale="#977400",
          hover="#333333", prihover="#5cb0fc", capfg="#c8c8c8")

THEMES = {"Graphite": GRAPHITE, "Paper": PAPER, "Moss": MOSS, "Coal": COAL, "RA": RA}

# Violet marks the user's RA role (role badge, developer box). It is used nowhere else, so it never reads as state or as "unlocked".
# RA style takes the hue of RA's "mastered" purple (#660066), lifted for contrast.
ROLE = {"Graphite": "#c4a3f0", "Paper": "#6b44c0", "Moss": "#c4a3f0", "Coal": "#c9a8f4", "RA": "#d08ad0"}


def _mix(a, b, t):
    a = [int(a[i:i + 2], 16) for i in (1, 3, 5)]; b = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(a, b))


for _n, _t in THEMES.items():
    _dark = _t["scheme"] == "dark"
    _t["role"] = ROLE[_n]
    _t["rolebg"] = _mix(_t["win"], ROLE[_n], .14 if _dark else .10)     # badge fill
    _t["roletint"] = _mix(_t["surf"], ROLE[_n], .07 if _dark else .05)  # developer box fill
    _t["roleedge"] = _mix(_t["surf"], ROLE[_n], .45)                    # badge and box border
    _t["roleline"] = _mix(_t["surf"], ROLE[_n], .22)                    # row divider inside the box


def lum(h):
    h = h.lstrip("#"); c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    c = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c]
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]


def cr(a, b):
    a, b = sorted([lum(a), lum(b)], reverse=True)
    return (a + 0.05) / (b + 0.05)


CHECKS = [  # (fg, bg, minimum, what)
    ("text", "win", 4.5, "text"), ("text", "now", 4.5, "text"), ("text", "surf", 4.5, "text"), ("text", "surf2", 4.5, "text on secondary button"),
    ("text2", "win", 4.5, "secondary text"), ("text2", "now", 4.5, "secondary text"), ("text2", "surf", 4.5, "secondary text"),
    ("muted", "now", 4.5, "log timestamps"), ("muted", "now", 4.5, "placeholder in field well"),
    ("goldtext", "now", 4.5, "unlocked count"), ("gold", "locked", 3.0, "lit tile vs locked tile"), ("gold", "now", 3.0, "lit tile vs pane"),
    ("stale", "locked", 3.0, "stale tile vs locked tile"),
    ("inkt", "ink", 4.5, "primary button label"), ("ink", "surf", 3.0, "switch on vs panel"), ("off", "surf", 3.0, "switch off vs panel"),
    ("live", "now", 4.5, "live status"), ("warn", "now", 4.5, "warning status"), ("warn", "now", 4.5, "WARNING in log"),
    ("err", "now", 4.5, "error status"), ("err", "surf", 4.5, "error helper / Sign out"), ("err", "errbg", 4.5, "Update failed"),
    ("text", "errbg", 4.5, "text in error box"), ("line2", "surf", 1.3, "control edge visible"),
    ("role", "rolebg", 4.5, "role badge"), ("text", "roletint", 4.5, "text in developer box"), ("text2", "roletint", 4.5, "secondary text in developer box"),
]

if __name__ == "__main__":
    for name, t in THEMES.items():
        bad = [(f, b, round(cr(t[f], t[b]), 2), m, w) for f, b, m, w in CHECKS if cr(t[f], t[b]) < m]
        stale_vs_gold = round(cr(t["stale"], t["gold"]), 2)
        print(f"{name}: {'OK' if not bad else bad}  (stale vs gold {stale_vs_gold})")
        for h in [v for k, v in t.items() if k not in ('scheme',) and v.startswith('#') and k not in ('live', 'warn', 'err', 'errbg', 'errline', 'warnbg', 'warnline', 'gold', 'goldtext', 'stale', 'role', 'rolebg', 'roletint', 'roleedge', 'roleline')]:
            r, g, b = (int(h[i:i + 2], 16) for i in (1, 3, 5))
            if b > r + 2 and b > g:
                print("   blue-leaning:", h)
