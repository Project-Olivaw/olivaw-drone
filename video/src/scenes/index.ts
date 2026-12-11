/** Scenes only this video has. A card in the timeline names one of them in its `card` field. */
import React from "react";

import { Card } from "../kit/types";
import { HowItWorks } from "./HowItWorks";

export const SCENES: Record<string, React.FC<{ card: Card; dur: number }>> = {
  how: HowItWorks,
};
