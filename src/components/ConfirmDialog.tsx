// Small confirm dialog (Q-6, U-3): plain translucent backdrop, no
// backdrop-filter, no animation. Escape/click-outside keep the choice.
// The optional second choice (`altLabel`/`onAlt`, PR 9's history delete:
// Move to trash vs Delete permanently…) renders between the two.
export default function ConfirmDialog({
  title,
  confirmLabel,
  cancelLabel,
  altLabel,
  onAlt,
  onConfirm,
  onCancel,
}: {
  title: string;
  confirmLabel: string;
  cancelLabel: string;
  altLabel?: string;
  onAlt?: () => void;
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
          {altLabel && onAlt && <button onClick={onAlt}>{altLabel}</button>}
          <button onClick={onCancel}>{cancelLabel}</button>
        </div>
      </div>
    </div>
  );
}
