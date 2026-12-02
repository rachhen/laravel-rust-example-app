interface Props {
    label: string;
    name: string;
    type?: string;
    defaultValue?: string | number;
    errors?: string;
    required?: boolean;
    min?: number;
    step?: string;
    placeholder?: string;
}

export default function Field({
    label,
    name,
    type = 'text',
    defaultValue,
    errors,
    required,
    min,
    step,
    placeholder,
}: Props) {
    return (
        <label className="block">
            <span className="mb-1 block text-sm font-medium text-[#1b1b18]">{label}</span>
            <input
                name={name}
                type={type}
                defaultValue={defaultValue}
                required={required}
                min={min}
                step={step}
                placeholder={placeholder}
                className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none transition focus:border-[#1b1b18]"
            />
            {errors && <span className="mt-1 block text-xs text-red-600">{errors}</span>}
        </label>
    );
}
