import ReactMarkdown from 'react-markdown'
import rehypeHighlight from 'rehype-highlight'

interface MarkdownProps {
  content: string
  className?: string
}

export function Markdown({ content, className = '' }: MarkdownProps) {
  return (
    <ReactMarkdown
      rehypePlugins={[rehypeHighlight]}
      components={{
        code({ node, inline, className, children, ...props }) {
          const match = /language-(\w+)/.exec(className || '')
          return !inline ? (
            <pre {...props} className={`rounded-lg bg-muted p-4 overflow-x-auto ${className}`}>
              <code className={className}>{children}</code>
            </pre>
          ) : (
            <code {...props} className={`rounded bg-muted px-1.5 py-0.5 font-mono text-sm ${className}`}>
              {children}
            </code>
          )
        },
        a({ href, children, ...props }) {
          return (
            <a
              href={href}
              target="_blank"
              rel="noopener noreferrer"
              className="text-primary hover:underline"
              {...props}
            >
              {children}
            </a>
          )
        },
        blockquote({ children, ...props }) {
          return (
            <blockquote
              className="border-l-4 border-primary/50 pl-4 italic text-muted-foreground my-2"
              {...props}
            >
              {children}
            </blockquote>
          )
        },
        table({ children, ...props }) {
          return (
            <div className="overflow-x-auto my-4">
              <table className="w-full border-collapse" {...props}>
                {children}
              </table>
            </div>
          )
        },
        th({ children, ...props }) {
          return (
            <th className="border border-muted p-2 text-left font-semibold bg-muted/50" {...props}>
              {children}
            </th>
          )
        },
        td({ children, ...props }) {
          return (
            <td className="border border-muted p-2" {...props}>
              {children}
            </td>
          )
        },
      }}
      className={className}
    >
      {content}
    </ReactMarkdown>
  )
}