const NAME = "io.github.rephlexzero.Pitterpat";

function tell() {
  const p = workspace.cursorPos;
  callDBus(NAME, "/Pointer", NAME, "Moved", `${p.x},${p.y}`);
}
workspace.cursorPosChanged.connect(tell);
tell();
