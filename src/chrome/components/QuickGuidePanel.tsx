import { BookOpen, SlidersHorizontal } from "lucide-react";
import { getMessages } from "../../shared/i18n";
import { updateSpotlightVars } from "../../shared/theme";
import type { AppStateSnapshot } from "../../shared/types";

interface QuickGuidePanelProps {
  state: AppStateSnapshot;
  onOpenControls: () => void;
}

export function QuickGuidePanel({
  state,
  onOpenControls,
}: QuickGuidePanelProps) {
  const t = getMessages(state.locale);
  const unlockKey = state.hotkeys.toggleClickThrough || t.disabledLabel;

  return (
    <section className="panel guide-panel">
      <div className="panel-heading-row">
        <div className="guide-title-wrap">
          <BookOpen size={14} />
          <div>
            <div className="panel-heading">{t.guideHeading}</div>
            <div className="control-sub">{t.guideSub}</div>
          </div>
        </div>
        <button
          type="button"
          className="primary-action-btn"
          onClick={onOpenControls}
        >
          <SlidersHorizontal size={12} />
          {t.guideGoControlsBtn}
        </button>
      </div>

      <div className="guide-steps">
        <div className="guide-card spotlight-card" onPointerMove={updateSpotlightVars}>
          <div className="guide-step-title">{t.guideStep1Title}</div>
          <p className="guide-step-desc">{t.guideStep1Desc}</p>
        </div>
        <div className="guide-card spotlight-card" onPointerMove={updateSpotlightVars}>
          <div className="guide-step-title">{t.guideStep2Title}</div>
          <p className="guide-step-desc">{t.guideStep2Desc}</p>
        </div>
        <div className="guide-card spotlight-card" onPointerMove={updateSpotlightVars}>
          <div className="guide-step-title">{t.guideStep3Title}</div>
          <p className="guide-step-desc">{t.guideStep3Desc}</p>
        </div>
        <div className="guide-card spotlight-card" onPointerMove={updateSpotlightVars}>
          <div className="guide-step-title">{t.guideStep4Title}</div>
          <p className="guide-step-desc">
            {t.guideStep4DescPrefix}
            <kbd className="guide-kbd">{unlockKey}</kbd>
            {t.guideStep4DescSuffix}
          </p>
        </div>
      </div>
    </section>
  );
}
