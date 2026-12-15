export type TransportVisibility = 'show' | 'hide' | null;

export interface TransportVisibilityInput {
  playing: boolean;
  autoplay: boolean;
  manualPinned: boolean;
  userPinned: boolean;
  started: boolean;
}

// null means keep the current visibility when the user has pinned a choice.
export function nextTransportVisibility(
  input: TransportVisibilityInput
): TransportVisibility {
  if (input.userPinned) return null;

  if (input.playing) {
    return input.autoplay && !input.manualPinned ? 'hide' : 'show';
  }

  return input.started ? 'show' : null;
}
