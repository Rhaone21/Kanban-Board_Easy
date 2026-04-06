import Sortable from 'sortablejs';

interface SortableOptions {
  group?: string | { name: string; pull?: boolean | string; put?: boolean | string };
  onEnd: (event: { item: HTMLElement; from: HTMLElement; to: HTMLElement; oldIndex: number; newIndex: number }) => void;
  animation?: number;
}

export function sortable(node: HTMLElement, options: SortableOptions) {
  let nextSibling: Node | null = null;

  const instance = Sortable.create(node, {
    group: options.group,
    animation: options.animation ?? 150,
    ghostClass: 'sortable-ghost',
    chosenClass: 'sortable-chosen',
    dragClass: 'sortable-drag',
    onStart: (evt) => {
      // Capture exactly where the node was originally
      nextSibling = evt.item.nextSibling;
    },
    onEnd: (evt) => {
      // REVERT the DOM changes made by SortableJS BEFORE passing to Svelte.
      // SortableJS physically moves the DOM element to the target list. 
      // This confuses Svelte 5's reactivity, which tries to reconcile the DOM,
      // resulting in ghost duplicates left in the target list. 
      // Returning the element to its original spot lets Svelte own the DOM updates completely.
      if (evt.item && evt.from) {
        if (nextSibling) {
          evt.from.insertBefore(evt.item, nextSibling);
        } else {
          evt.from.appendChild(evt.item);
        }
      }

      options.onEnd({
        item: evt.item,
        from: evt.from,
        to: evt.to,
        oldIndex: evt.oldIndex ?? 0,
        newIndex: evt.newIndex ?? 0,
      });
    },
  });

  return {
    update(newOptions: SortableOptions) {
      // options are captured in closure; no dynamic update needed
    },
    destroy() {
      instance.destroy();
    },
  };
}
