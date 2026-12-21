// The two events sent by lib/nav.ts.
declare namespace svelteHTML {
  interface HTMLAttributes<T> {
    /** The player moved onto this item. */
    onpick?: (event: CustomEvent) => void;
    onpickcapture?: (event: CustomEvent) => void;
    /** A direction was pressed while on this item. Cancel it to keep the focus here. */
    onsteer?: (event: CustomEvent<{ dir: 'up' | 'down' | 'left' | 'right'; repeat: boolean }>) => void;
  }
}
