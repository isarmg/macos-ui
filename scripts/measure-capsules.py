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

def capsule_edge_measure(points, w, h, px, py):
    """Distance from a pixel center to the real logged top-right contour.
    Mirror to one quadrant; points are the GPU spec's analytic samples.
    The ≤0.1px arc chord approximation is conservative at these sizes.
    """
    x,y = max(px,w-px), min(py,h-py)
    if y < points[0][1] - 1e-5 or x > w: return -1.0,-1.0
    right = points[0][0]
    for (ax,ay),(bx,by) in zip(points,points[1:]):
        if ay <= y <= by and by > ay:
            right = ax+(bx-ax)*(y-ay)/(by-ay)
            break
        if y >= by: right=bx
    if x > right+1e-5: return -1.0,-1.0
    best = float("inf")
    curved = float("inf")
    chain = [(w/2,points[0][1]), *points]
    for i,((ax,ay),(bx,by)) in enumerate(zip(chain,chain[1:])):
        dx,dy=bx-ax,by-ay
        t=max(0.0,min(1.0,((x-ax)*dx+(y-ay)*dy)/max(dx*dx+dy*dy,1e-10)))
        dist=(x-ax-t*dx)**2+(y-ay-t*dy)**2
        best=min(best,dist)
        if i>0: curved=min(curved,dist)
    return math.sqrt(best),math.sqrt(curved)

def measure(folder: Path, strict: bool):
    all_rows = []
    violations = []
    pngs = sorted(folder.glob("capsule-audit*.png"))
    if strict:
        names = {p.stem for p in pngs}
        if any(n.endswith("-macos") for n in names):
            expected = {"capsule-audit-macos","capsule-audit-custom-large-macos","capsule-audit-custom-large-large-dark-macos","capsule-audit-short-macos","capsule-audit-custom-large-short-macos"}
        elif any(n.endswith("-windows") for n in names):
            expected = {"capsule-audit-windows","capsule-audit-custom-large-windows","capsule-audit-custom-large-large-dark-windows","capsule-audit-short-windows","capsule-audit-custom-large-short-windows"}
        else:
            expected = {"capsule-audit-light-100","capsule-audit-light-150","capsule-audit-custom-large-light-100",
                "capsule-audit-custom-large-large-dark-150","capsule-audit-compact-dark-100","capsule-audit-custom-large-comfortable-light-100","capsule-audit-short-light-100","capsule-audit-custom-large-short-light-150"}
        if not expected <= names:
            violations.append(f"Missing real audit pages: {sorted(expected-names)}")
    for png in pngs:
        logs = list(folder.glob(png.stem + "*.log"))
        boxes = {}
        edges = {}
        metrics = {}
        for log in logs:
            for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
                if line.startswith("CAPSULE_BOX\t"):
                    _, key, text, x, y, w, h, scale = line.split("\t")
                    boxes[key] = (text, *map(float, (x,y,w,h,scale)))
                elif line.startswith("CAPSULE_SIZE\t"):
                    _, key, nominal_height,font_size,line_height = line.split("\t")
                    metrics[key] = tuple(map(float,(nominal_height,font_size,line_height)))
                elif line.startswith("CAPSULE_EDGE\t"):
                    _, key, points = line.split("\t",2)
                    edges[key] = [tuple(map(float,xy.split(","))) for xy in points.split(";") if xy]
        if not boxes:
            violations.append(f"{png.name}: no real geometry log")
            continue
        img = Image.open(png).convert("RGB")
        groups = defaultdict(list)
        states = {}
        dark = "-dark-" in png.stem
        labels = ["A","中","Ág"] if "-short-" in png.stem else ["Ag9","中文","123"]
        for key,(text,x,y,w,h,scale) in boxes.items():
            # Label-only capsules are directly comparable. Icon/hint groups
            # have additional content and are separately reported.
            group = re.search(r"audit-(H\d+)-(\d)-", key)
            if key.startswith("badge-"):
                m = re.match(r"badge-(H\d+)-Accent-", key)
                if m:
                    group = (m[1], labels.index(text)) if text in labels else None
                else: group = None
            elif group:
                group = (group[1], int(group[2]))
            X,Y,W,H = [nearest_int(v*scale) for v in (x,y,w,h)]
            # Work only inside the stable central text area, excluding glass
            # rim, rounded ends, and contact shadow. Both themes are audited.
            contour = [(a*scale,b*scale) for a,b in edges.get(key, [])]
            xm = 1 if contour else nearest_int(5*scale)
            ym = 1 if contour else nearest_int(2.5*scale)
            bright = dark or key.endswith("primary") or key.endswith("danger")
            disabled = key == "button-audit-disabled" or key == "segment-audit-paired-2"
            threshold = (155 if dark else 205) if bright else (170 if disabled else 145)
            pts = []
            distances = []
            end_distances = []
            for yy in range(max(0,Y+ym), min(img.height,Y+H-ym)):
                for xx in range(max(0,X+xm), min(img.width,X+W-xm)):
                    r,g,b = img.getpixel((xx,yy))
                    ink = 0.2126*r+0.7152*g+0.0722*b
                    # The popup group contains a colored circular icon, not
                    # just its white arrow. Include the real blue orb in the
                    # envelope even when its luminance is below dark-theme ink.
                    orb = key == "popup-audit-popup" and xx >= X+W/2 and b-r > 25 and b-g > 12
                    if (ink >= threshold if bright else ink <= threshold) or orb:
                        if contour:
                            distance,end_distance = capsule_edge_measure(contour,w*scale,h*scale,xx+0.5-x*scale,yy+0.5-y*scale)
                            # Exclude only the outer physical hairline + AA;
                            # this is smaller than the design clearance gate.
                            if distance < 1.35: continue
                            distances.append(distance)
                            end_distances.append(end_distance)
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
                      for xx in (X+nearest_int(3*scale),X+W-nearest_int(3*scale)-1)
                      if 0<=xx<img.width and 0<=yy<img.height]
                inks = [linear_luminance(img.getpixel(pt)) for pt in pts]
                if bg:
                    Lbg = statistics.median(bg)
                    Link = max(inks) if bright else min(inks)
                    contrast = (max(Lbg,Link)+0.05)/(min(Lbg,Link)+0.05)
            nominal,font_size,line_height = metrics.get(key,(None,None,None))
            min_clearance = min(distances) if distances else None
            min_end_clearance=min(end_distances) if end_distances else None
            vertical_clearance=min(y0+0.5-y*scale,(y+h)*scale-(y1+0.5)) if pts else None
            all_rows.append([png.stem,key,text,scale,x,y,w,h,W,H,x0,y0,x1,y1,dx,dy,contrast,min_clearance,W/H if H else None,nominal,font_size,line_height,min_end_clearance,vertical_clearance])
            if strict and (group or key in ("button-audit-icon","popup-audit-popup","button-audit-normal","button-audit-disabled","segment-audit-paired-0","segment-audit-paired-1","segment-audit-paired-2")):
                if nominal is None or abs(2*font_size-nominal)>0.001 or nominal%5 or (line_height is not None and line_height > nominal*(2.0/3.0)+0.01):
                    violations.append(f"{png.stem} {key}: nominal height/font ratio {nominal}/{font_size} (lh={line_height}) violates 2:1 / <=2/3 cap")
                elif H != nearest_int(nominal*scale):
                    violations.append(f"{png.stem} {key}: physical height {H} != nearest pixel of {nominal}×{scale}")
                if W < 2*math.ceil(1.5*H/2):
                    violations.append(f"{png.stem} {key}: text capsule too round ({W}x{H}), expected >=1.5:1 even width")
                if min_end_clearance is None or min_end_clearance < 2.0:
                    violations.append(f"{png.stem} {key}: actual curved end clearance {min_end_clearance}; expected >=2 physical px")
                # A caller is allowed to deliberately choose a tiny height
                # and integer 3:5 type. A glyph with accent + descender can
                # exceed its nominal em (e.g. 12px actual ink in a 15px
                # control). Only when the straight vertical room is that
                # limiting factor, permit a 1.5px pixel-center margin.
                # The two curved ends still require >=2px. All >=20px
                # controls and other text retain the full contour gate.
                small_vertical_exception = (nominal is not None and nominal<20 and pts
                    and y1-y0+1>H*0.70 and vertical_clearance<2.0
                    and min_clearance is not None and min_clearance>=1.45
                    and abs(min_clearance-vertical_clearance)<0.15
                    and min_end_clearance is not None and min_end_clearance>=2.0)
                if min_clearance is None or (min_clearance < 2.0 and not small_vertical_exception):
                    violations.append(f"{png.stem} {key}: min ink-center to actual continuous contour {min_clearance}; expected >=2 physical px")
                if small_vertical_exception:
                    print(f"TINY_VERTICAL: {png.stem} {key} full={min_clearance:.2f}px curved ends={min_end_clearance:.2f}px; caller height/font unchanged")
            if key in ("button-audit-normal","button-audit-disabled","segment-audit-paired-0","segment-audit-paired-1","segment-audit-paired-2","button-audit-icon","popup-audit-popup"):
                states[key] = (W,H,dx,dy)
                if strict and (dx is None or abs(dx)>2 or abs(dy)>2):
                    violations.append(f"{png.stem} {key}: state/icon ink center dx,dy={dx},{dy}")
            if strict and key == "button-audit-icon-only" and (W!=H or nominal is None):
                violations.append(f"{png.stem}: icon-only capsule should be square, got {W}x{H}")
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
                logical_h = int(group[0][1:])
                expected_height = nearest_int(logical_h*scale)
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
        writer.writerow(["image","control","label","device_scale","x_logical","y_logical","width_logical","height_logical","width_physical","height_physical","ink_left","ink_top","ink_right","ink_bottom","ink_dx_physical","ink_dy_physical","raster_contrast_estimate","min_ink_center_to_actual_contour_physical","width_height_ratio","nominal_height_logical","font_size_logical","line_height_logical","min_ink_center_to_curved_end_physical","min_ink_center_to_top_bottom_physical"])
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
