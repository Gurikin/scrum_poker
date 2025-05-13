import React, { useState } from 'react';
import { FiLink } from 'react-icons/fi'; // Или используйте иконку из вашего UI-кита

const CopyRoomLinkButton = ({ roomId }) => {
    const [isCopied, setIsCopied] = useState(false);

    const copyToClipboard = () => {
        const roomUrl = `${window.location.origin}/room/${roomId}`;

        navigator.clipboard.writeText(roomUrl)
            .then(() => {
                setIsCopied(true);
                setTimeout(() => setIsCopied(false), 2000);
            })
            .catch(err => {
                console.error('Failed to copy:', err);
                // Fallback для старых браузеров
                const textArea = document.createElement('textarea');
                textArea.value = roomUrl;
                document.body.appendChild(textArea);
                textArea.select();
                document.execCommand('copy');
                document.body.removeChild(textArea);
                setIsCopied(true);
                setTimeout(() => setIsCopied(false), 2000);
            });
    };

    return (
        <button
            onClick={copyToClipboard}
            className="copy-link-button"
            aria-label="Copy room link"
        >
            <FiLink />
            {isCopied ? 'Copied!' : 'Copy Room Link'}
        </button>
    );
};

export default CopyRoomLinkButton;