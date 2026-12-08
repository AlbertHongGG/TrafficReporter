import styles from './SegmentedControl.module.css';

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

interface SegmentedControlProps<T extends string> {
  options: readonly SegmentedOption<T>[];
  value: T;
  onChange: (next: T) => void;
  disabled?: boolean;
  fullWidth?: boolean;
  size?: 'default' | 'compact';
  ariaLabel?: string;
}

export function SegmentedControl<T extends string>({
  options,
  value,
  onChange,
  disabled = false,
  fullWidth = false,
  size = 'default',
  ariaLabel,
}: SegmentedControlProps<T>) {
  const containerClasses = [
    styles.segmented,
    size === 'compact' ? styles.compact : '',
    fullWidth ? styles.fullWidth : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div role="radiogroup" aria-label={ariaLabel} className={containerClasses}>
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={disabled}
            onClick={() => onChange(opt.value)}
            className={`${styles.option} ${active ? styles.optionActive : ''}`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
