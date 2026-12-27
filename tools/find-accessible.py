"""Find the coordinates of a visible GTK accessibility node by its accessible name."""
import sys,time,pyatspi
name=sys.argv[1]
def walk(node,depth=0):
    if depth>20:return
    try:
        if node.name and (node.name==name or ("--exact" not in sys.argv and node.name.startswith(name))) and node.getState().contains(pyatspi.STATE_SHOWING):
            if "--editable" not in sys.argv or node.getState().contains(pyatspi.STATE_EDITABLE):
                e=node.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
                if e.width>0 and e.height>0:
                    yield (node,e.x+e.width//2,e.y+e.height//2)
        for i in range(node.childCount):
            child=node.getChildAtIndex(i)
            if child is not None:yield from walk(child,depth+1)
    except Exception: return
for _ in range(60):
    try:
        for node,x,y in walk(pyatspi.Registry.getDesktop(0)):
            if "--text" in sys.argv:
                q=node.queryText();print(q.getText(0,q.characterCount))
            else:print(x,y)
            sys.exit(0)
    except Exception:pass
    time.sleep(.25)
raise SystemExit("Visible accessible node not found: "+name)
