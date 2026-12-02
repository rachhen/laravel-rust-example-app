export interface Address {
    id: number;
    customer_id: number;
    kind: 'shipping' | 'billing';
    line_1: string;
    line_2: string | null;
    city: string;
    state: string | null;
    postcode: string;
    country: string;
}

export interface Customer {
    id: number;
    name: string;
    email: string;
    phone: string | null;
    addresses?: Address[];
    orders?: Order[];
}

export interface Product {
    id: number;
    sku: string;
    name: string;
    price: string;
    stock_quantity: number;
    low_stock_threshold: number;
}

export type OrderStatus = 'pending' | 'paid' | 'fulfilling' | 'shipped' | 'delivered' | 'cancelled';

export interface OrderItem {
    id: number;
    quantity: number;
    unit_price: string;
    product?: Product;
}

export type ShipmentStatus = 'pending' | 'shipped' | 'delivered';

export interface Shipment {
    id: number;
    carrier: string;
    tracking_number: string | null;
    status: ShipmentStatus;
    shipped_at: string | null;
}

export interface Order {
    id: number;
    status: OrderStatus;
    total: string;
    placed_at: string;
    created_at: string;
    customer?: Customer;
    items?: OrderItem[];
    shipments?: Shipment[];
}

export interface CustomerFilters {
    search?: string | null;
}

export interface ProductFilters {
    search?: string | null;
}

export interface OrderFilters {
    search?: string | null;
    status?: OrderStatus | null;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links: PaginationLink[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
}

export interface SessionUser {
    id: number;
    name: string;
    email: string;
}

export interface Organization {
    id: number;
    name: string;
    plan: 'free' | 'pro';
}

export interface SharedProps {
    name: string;
    status?: string | null;
    error?: string | null;
    user?: SessionUser | null;
    organization?: Organization | null;
    [key: string]: unknown;
}

export function money(value: string | number | null): string {
    return `$${Number(value ?? 0).toFixed(2)}`;
}

export function dateLabel(value: string): string {
    return new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
}
