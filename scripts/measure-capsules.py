#!/usr/bin/env python3
"""Measure actual control layout bounds and PNG ink, never regenerate images."""
import argparse
import csv
import math
import re
import statistics
from collections import defaultdict
from pathlib import Path
from PIL import Image

def linear_luminance(rgb):
    def channel(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return sum(w * channel(v) for w,v in zip((0.2126,0.7152,0.0722),rgb))

def nearest_int(value):
    return math.floor(value + 0.5)

def measure(folder: Path, strict: bool):
    all_rows = []
    violations = []
    pngs = sorted(folder.glob("capsule-audit*.png"))
    if strict:
        names = {p.stem for p in pngs}
        if any(n.endswith("-macos") for n in names):
            expected = {"capsule-audit-macos","capsule-audit-md-xl-macos","capsule-audit-md-xl-large-dark-macos"}
        elif any(n.endswith("-windows") for n in names):
            expected = {"capsule-audit-windows","capsule-audit-md-xl-windows","capsule-audit-md-xl-large-dark-windows"}
        else:
            expected = {"capsule-audit-light-100","capsule-audit-light-150","capsule-audit-md-xl-light-100",
                "capsule-audit-md-xl-large-dark-150","capsule-audit-compact-dark-100","capsule-audit-md-xl-comfortable-light-100"}
        if not expected <= names:
            violations.append(f"Missing real audit pages: {sorted(expected-names)}")
    for png in pngs:
        logs = list(folder.glob(png.stem + "*.log"))
        boxes = {}
        for log in logs:
            for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
                if line.startswith("CAPSULE_BOX\t"):
                    _, key, text, x, y, w, h, scale = line.split("\t")
                    boxes[key] = (text, *map(float, (x,y,w,h,scale)))
        if not boxes:
            violations.append(f"{png.name}: no real geometry log")
            continue
        img = Image.open(png).convert("RGB")
        groups = defaultdict(list)
        states = {}
        dark = "-dark-" in png.stem
        density = 1.16 if "-large-" in png.stem else 1.08 if "-comfortable-" in png.stem else 0.92 if "-compact-" in png.stem else 1.0
        for key,(text,x,y,w,h,scale) in boxes.items():
            # Label-only capsules are directly comparable. Icon/hint groups
            # have additional content and are separately reported.
            group = re.search(r"audit-(Xs|Sm|Md|Xl)-(\d)-", key)
            if key.startswith("badge-"):
                m = re.match(r"badge-(Xs|Sm|Md|Xl)-Accent-", key)
                if m:
                    group = (m[1], ["Ag9","中文","123"].index(text)) if text in ["Ag9","中文","123"] else None
                else: group = None
            elif group:
                group = (group[1], int(group[2]))
            X,Y,W,H = [round(v*scale) for v in (x,y,w,h)]
            # Work only inside the stable central text area, excluding glass
            # rim, rounded ends, and contact shadow. Both themes are audited.
            xm = round((3 if key.startswith("chip-") else 5)*scale)
            ym = round(2.5*scale)
            bright = dark or key.endswith("primary") or key.endswith("danger")
            disabled = key == "button-audit-disabled" or key == "segment-audit-paired-2"
            threshold = (155 if dark else 205) if bright else (170 if disabled else 145)
            pts = []
            for yy in range(max(0,Y+ym), min(img.height,Y+H-ym)):
                for xx in range(max(0,X+xm), min(img.width,X+W-xm)):
                    r,g,b = img.getpixel((xx,yy))
                    ink = 0.2126*r+0.7152*g+0.0722*b
                    # The popup group contains a colored circular icon, not
                    # just its white arrow. Include the real blue orb in the
                    # envelope even when its luminance is below dark-theme ink.
                    orb = key == "popup-audit-popup" and xx >= X+W/2 and b-r > 25 and b-g > 12
                    if (ink >= threshold if bright else ink <= threshold) or orb:
                        pts.append((xx,yy))
            if pts:
                x0,y0=min(p[0] for p in pts),min(p[1] for p in pts)
                x1,y1=max(p[0] for p in pts),max(p[1] for p in pts)
                dx,dy=(x0+x1+1)/2-(X+W/2),(y0+y1+1)/2-(Y+H/2)
            else:
                x0=y0=x1=y1=dx=dy=None
            # Strongest real ink and central side background (not an assumed
            # token): measured contrast is a raster lower bound, not WCAG
            # nominal foreground color, because thin anti-aliasing reduces it.
            contrast = None
            if pts:
                bg = [linear_luminance(img.getpixel((xx,yy))) for yy in range(Y+H//2-1,Y+H//2+2)
                      for xx in (X+xm,X+W-xm-1)
                      if 0<=xx<img.width and 0<=yy<img.height]
                inks = [linear_luminance(img.getpixel(pt)) for pt in pts]
                if bg:
                    Lbg = statistics.median(bg)
                    Link = max(inks) if bright else min(inks)
                    contrast = (max(Lbg,Link)+0.05)/(min(Lbg,Link)+0.05)
            all_rows.append([png.stem,key,text,scale,x,y,w,h,W,H,x0,y0,x1,y1,dx,dy,contrast])
            if key in ("button-audit-normal","button-audit-disabled","segment-audit-paired-0","segment-audit-paired-1","segment-audit-paired-2","button-audit-icon","popup-audit-popup"):
                states[key] = (W,H,dx,dy)
                if strict and (dx is None or abs(dx)>2 or abs(dy)>2):
                    violations.append(f"{png.stem} {key}: state/icon ink center dx,dy={dx},{dy}")
            if strict and (X<0 or Y<0 or X+W>img.width or Y+H>img.height):
                violations.append(f"{png.stem} {key}: cropped control outside PNG")
            if group:
                groups[group].append((key,W,H,dx,dy,scale))
                if strict and (dx is None or abs(dx)>2.0 or abs(dy)>2.0):
                    violations.append(f"{png.stem} {key}: ink center dx,dy={dx},{dy} physical px")
        if strict:
            for group,rows in groups.items():
                if len(rows) != 8:
                    violations.append(f"{png.stem} {group}: expected 8 real capsules, got {len(rows)}")
                dims = {(r[1],r[2]) for r in rows}
                if len(dims) != 1:
                    violations.append(f"{png.stem} {group}: mismatched physical dimensions {dims}")
                scale = rows[0][-1]
                nominal = {"Xs":20,"Sm":24,"Md":28,"Xl":36}[group[0]]
                logical_h = nearest_int(nominal * (1+(density-1)*0.75))
                expected_height = nearest_int(logical_h*scale/2)*2
                if any(r[2]!=expected_height for r in rows):
                    violations.append(f"{png.stem} {group}: expected height {expected_height}")
            labels = ["button-audit-normal","button-audit-disabled","segment-audit-paired-0","segment-audit-paired-1","segment-audit-paired-2"]
            present = [states[k][:2] for k in labels if k in states]
            if len(present)!=len(labels) or len(set(present))!=1:
                violations.append(f"{png.stem}: state dimensions differ {present}")
            if len(groups)!=6:
                violations.append(f"{png.name}: expected 6 label/size groups, got {len(groups)}")
        print(f"{png.name}: {len(boxes)} real boxes, {len(groups)} comparison groups")
    if not all_rows:
        violations.append(f"{folder}: no capsule audit PNGs")
    with (folder/"capsule-measurements.csv").open("w",newline="",encoding="utf-8") as out:
        writer=csv.writer(out)
        writer.writerow(["image","control","label","device_scale","x_logical","y_logical","width_logical","height_logical","width_physical","height_physical","ink_left","ink_top","ink_right","ink_bottom","ink_dx_physical","ink_dy_physical","raster_contrast_estimate"])
        writer.writerows(all_rows)
    if violations:
        for violation in violations: print("AUDIT:",violation)
        raise SystemExit(1)
    print(f"Measured {len(all_rows)} control boxes; CSV saved.")

if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("--strict", action="store_true")
    args=parser.parse_args()
    measure(args.folder,args.strict)
