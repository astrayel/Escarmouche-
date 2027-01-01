"""Test du Studio MCP, depuis les sources avec GODOT ou à côté du jeu exporté."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path


def main(exe):
    with tempfile.TemporaryDirectory() as directory:
        def call(name, **kwargs):
            result = subprocess.run(
                [exe, "--mcp", "--units-dir", directory],
                input=json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                                  "params": {"name": name, "arguments": kwargs}}) + "\n",
                capture_output=True, encoding="utf-8", timeout=60, check=True)
            data = json.loads(result.stdout)["result"]
            assert not data.get("isError"), data
            item = data["content"][0]
            return item if item["type"] == "image" else json.loads(item["text"])

        assert len(call("list_unit_templates")) == 30
        assert call("get_unit_template", model="tank")["appearance"]["costume"] == "tank"
        unit = "tank_perso"
        call("create_from_template", model="tank", id=unit)
        path = Path(directory, unit + ".json")
        info = json.loads(path.read_text(encoding="utf-8"))
        info["mod_test"] = True
        path.write_text(json.dumps(info), encoding="utf-8")
        points = [[.5, .5], {"origin": [0, 20, 0], "direction": [0, -1, 0]}]

        def sample(channel):
            return [p["value"] for p in call("inspect_texture", id=unit, channel=channel,
                                            points=points)["samples"]]

        before = sample("color")
        team = sample("team")
        operations = [{"tool": "brush", "points": [p], "color": "#ab3212"} for p in points]
        call("paint_texture", id=unit, operations=operations, dry_run=True)
        assert not list(Path(directory).glob("*.png"))
        call("paint_texture", id=unit, operations=operations)
        assert sample("color") == ["#ab3212"] * 2
        assert sample("team") == team
        call("paint_texture", id=unit, channel="roughness",
             operations=[{"tool": "brush", "points": points[:1], "value": .25}])
        assert abs(sample("roughness")[0] - .25) < .01
        call("paint_texture", id=unit, operations=[{"tool": "erase", "points": [p]} for p in points])
        assert sample("color") == before
        assert json.loads(path.read_text(encoding="utf-8"))["mod_test"]
        assert call("preview_texture", id=unit)["data"].startswith("iVBOR")
        print("Studio MCP OK")


if __name__ == "__main__":
    main(sys.argv[1])
