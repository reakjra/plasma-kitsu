"use strict";

const OVERLAY_CLASS = "plasma-kitsu";

let covered = null;
let lifted = null;

function isOverlay(window) {
    return window.resourceClass === OVERLAY_CLASS;
}

function lift(overlay) {
    if (!covered || covered === lifted || !covered.fullScreen || covered.output !== overlay.output)
        return;
    restore();
    if (!covered.keepAbove) {
        lifted = covered;
        lifted.keepAbove = true;
        lifted.fullScreenChanged.connect(restoreWindowed);
    }
    workspace.raiseWindow(covered);
}

function restore() {
    if (!lifted)
        return;
    const window = lifted;
    lifted = null;
    window.fullScreenChanged.disconnect(restoreWindowed);
    window.keepAbove = false;
}

function restoreWindowed() {
    if (lifted && !lifted.fullScreen)
        restore();
}

function forget(window) {
    if (window === lifted)
        lifted = null;
    if (window === covered)
        covered = null;
}

function follow(window) {
    if (window && isOverlay(window)) {
        lift(window);
        return;
    }
    restore();
    if (window)
        covered = window;
}

workspace.windowActivated.connect(follow);
workspace.windowRemoved.connect(forget);
follow(workspace.activeWindow);
