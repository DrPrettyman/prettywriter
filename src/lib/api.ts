import { invoke } from "@tauri-apps/api/core";
import type {
  Document,
  DocumentSummary,
  CreateDocumentInput,
  UpdateDocumentInput,
  Category,
} from "./types";

export async function listDocuments(): Promise<DocumentSummary[]> {
  return invoke("list_documents");
}

export async function getDocument(id: number): Promise<Document> {
  return invoke("get_document", { id });
}

export async function createDocument(
  input: CreateDocumentInput = {},
): Promise<Document> {
  return invoke("create_document", { input });
}

export async function updateDocument(
  id: number,
  input: UpdateDocumentInput,
): Promise<Document> {
  return invoke("update_document", { id, input });
}

export async function deleteDocument(id: number): Promise<void> {
  return invoke("delete_document", { id });
}

export async function listCategories(): Promise<Category[]> {
  return invoke("list_categories");
}

export async function createCategory(
  name: string,
  parentId?: number,
): Promise<Category> {
  return invoke("create_category", { name, parentId });
}

export async function deleteCategory(id: number): Promise<void> {
  return invoke("delete_category", { id });
}

export async function ensureCategoryPath(path: string): Promise<number> {
  return invoke("ensure_category_path", { path });
}

