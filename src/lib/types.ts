export interface Document {
  id: number;
  title: string;
  body: string;
  tags: string[];
  category_id: number | null;
  created_at: string;
  updated_at: string;
}

export interface DocumentSummary {
  id: number;
  title: string;
  preview: string;
  tags: string[];
  category_id: number | null;
  created_at: string;
  updated_at: string;
}

export interface CreateDocumentInput {
  title?: string;
  body?: string;
  tags?: string[];
  category_id?: number;
}

export interface UpdateDocumentInput {
  title?: string;
  body?: string;
  tags?: string[];
  category_id?: number | null;
}

export interface Category {
  id: number;
  name: string;
  parent_id: number | null;
  created_at: string;
}

export interface CategoryTreeNode {
  id: number;
  name: string;
  parent_id: number | null;
  children: CategoryTreeNode[];
}
