"""Check that real-data benchmark figures exist and decode in both formats."""

from pathlib import Path
import sys
import xml.etree.ElementTree as ET
import matplotlib.image

NAMES = (
    "scheduling-gantt", "priority-timeline", "first-response", "turnaround", "maximum-ready-wait",
    "cpu-and-fairness", "starvation-pressure", "trace-overhead",
)

root = Path(sys.argv[1]) / "figures"
for name in NAMES:
    svg = ET.parse(root / f"{name}.svg").getroot()
    assert svg.tag.endswith("}svg") and svg.attrib.get("viewBox"), name
    image = matplotlib.image.imread(root / f"{name}.png")
    assert image.shape[0] > 400 and image.shape[1] > 600 and float(image[:, :, :3].min()) < 0.6, name
schedule = (root / "scheduling-gantt.svg").read_text(encoding="utf-8")
assert "system activity unknown" in schedule
print(f"{len(NAMES)} figures verified as both PNG and SVG")
