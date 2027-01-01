import { connect } from "@spacering-net/codeg-extension/frame"

import { startFigCraftFrame } from "./frame-bridge"

void startFigCraftFrame(() => connect(), window)

