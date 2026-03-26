import { writable, derived } from "svelte/store";
import type {
  DocumentSummary,
  Document,
  Category,
  CategoryTreeNode,
} from "./types";

export const documents = writable<DocumentSummary[]>([]);
export const categories = writable<Category[]>([]);
export const selectedDocumentId = writable<number | null>(null);
export const currentDocument = writable<Document | null>(null);
export const sidebarVisible = writable(true);
export const sidebarMode = writable<"recent" | "category" | "tags">("recent");
export const spellcheckEnabled = writable(true);
export const editorFontSize = writable(12);
export const editorWidth = writable(3); // index into width steps

export const categoryTree = derived(categories, ($categories) => {
  const map = new Map<number, CategoryTreeNode>();
  const roots: CategoryTreeNode[] = [];

  for (const cat of $categories) {
    map.set(cat.id, {
      id: cat.id,
      name: cat.name,
      parent_id: cat.parent_id,
      children: [],
    });
  }

  for (const cat of $categories) {
    const node = map.get(cat.id)!;
    if (cat.parent_id !== null) {
      const parent = map.get(cat.parent_id);
      if (parent) {
        parent.children.push(node);
      }
    } else {
      roots.push(node);
    }
  }

  return roots;
});

export function buildCategoryPath(
  categoryId: number,
  allCategories: Category[],
): string {
  const parts: string[] = [];
  let current = allCategories.find((c) => c.id === categoryId);
  while (current) {
    parts.unshift(current.name);
    current = current.parent_id
      ? allCategories.find((c) => c.id === current!.parent_id)
      : undefined;
  }
  return parts.join("/");
}
