// Small confirm dialog (Q-6, U-3): plain translucent backdrop, no
// backdrop-filter, no animation. Escape/click-outside keep the choice.
export default function ConfirmDialog({
  title,
  confirmLabel,
  cancelLabel,
  onConfirm,
  onCancel,
}: {
  title: string;
  confirmLabel: string;
  cancelLabel: string;
  onConfirm(): void;
  onCancel(): void;
}) {
  return (
    <div className="dialog-backdrop" onClick={onCancel}>
      <div
        className="dialog card"
        role="alertdialog"
        aria-modal="true"
        aria-label={title}
        onClick={(e) => e.stopPropagation()}
      >
        <p className="dialog-title">{title}</p>
        <div className="dialog-actions">
          <button className="primary" autoFocus onClick={onConfirm}>
            {confirmLabel}
          </button>
          <button onClick={onCancel}>{cancelLabel}</button>
        </div>
      </div>
    </div>
  );
}
