#!/usr/bin/env python3
"""Measure actual control layout bounds and PNG ink, never regenerate images."""
import argparse
import csv
import math
import re
from collections import defaultdict
from pathlib import Path
from PIL import Image

def measure(folder: Path, strict: bool):
    all_rows = []
    violations = []
    for png in sorted(folder.glob("capsule-audit*.png")):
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
        for key,(text,x,y,w,h,scale) in boxes.items():
            # Label-only capsules are directly comparable. Icon/hint groups
            # have additional content and are separately reported.
            group = re.search(r"audit-(Xs|Sm)-(\d)-", key)
            if key.startswith("badge-"):
                m = re.match(r"badge-(Xs|Sm)-Accent-", key)
                if m:
                    group = (m[1], ["Ag9","中文","123"].index(text)) if text in ["Ag9","中文","123"] else None
                else: group = None
            elif group:
                group = (group[1], int(group[2]))
            X,Y,W,H = [round(v*scale) for v in (x,y,w,h)]
            # Work only inside the stable central text area, excluding glass
            # rim, rounded ends, and contact shadow. Audit always uses light.
            xm = round((3 if key.startswith("chip-") else 5)*scale)
            ym = round(2.5*scale)
            bright = key.endswith("primary") or key.endswith("danger")
            pts = []
            for yy in range(max(0,Y+ym), min(img.height,Y+H-ym)):
                for xx in range(max(0,X+xm), min(img.width,X+W-xm)):
                    r,g,b = img.getpixel((xx,yy))
                    ink = 0.2126*r+0.7152*g+0.0722*b
                    if (ink >= 205 if bright else ink <= 145):
                        pts.append((xx,yy))
            if pts:
                x0,y0=min(p[0] for p in pts),min(p[1] for p in pts)
                x1,y1=max(p[0] for p in pts),max(p[1] for p in pts)
                dx,dy=(x0+x1+1)/2-(X+W/2),(y0+y1+1)/2-(Y+H/2)
            else:
                x0=y0=x1=y1=dx=dy=None
            all_rows.append([png.stem,key,text,scale,x,y,w,h,W,H,x0,y0,x1,y1,dx,dy])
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
                expected_height = round((20 if group[0]=="Xs" else 24)*scale/2)*2
                if any(r[2]!=expected_height for r in rows):
                    violations.append(f"{png.stem} {group}: expected height {expected_height}")
            if len(groups)!=6:
                violations.append(f"{png.name}: expected 6 label/size groups, got {len(groups)}")
        print(f"{png.name}: {len(boxes)} real boxes, {len(groups)} comparison groups")
    if not all_rows:
        violations.append(f"{folder}: no capsule audit PNGs")
    with (folder/"capsule-measurements.csv").open("w",newline="",encoding="utf-8") as out:
        writer=csv.writer(out)
        writer.writerow(["image","control","label","device_scale","x_logical","y_logical","width_logical","height_logical","width_physical","height_physical","ink_left","ink_top","ink_right","ink_bottom","ink_dx_physical","ink_dy_physical"])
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
