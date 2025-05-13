import React, { useState } from 'react';
import { patchRoomParticipant } from '../../api/roomApi';

const RoomAccessModal = ({ roomId, onJoin }) => {
    const [userName, setUserName] = useState('');
    const [isSubmitting, setIsSubmitting] = useState(false);
    const [error, setError] = useState('');

    const handleSubmit = async (e) => {
        e.preventDefault();
        if (!userName.trim()) {
            setError('Please enter your name');
            return;
        }

        setIsSubmitting(true);
        try {
            await patchRoomParticipant(roomId, userName);
            onJoin(userName);
        } catch (err) {
            setError(err.response?.data?.message || 'Failed to join room');
        } finally {
            setIsSubmitting(false);
        }
    };

    return (
        <div className="room-access-modal">
            <div className="modal-content">
                <h3>Join Room</h3>
                <p>Please enter your name to join the planning session</p>

                <form onSubmit={handleSubmit}>
                    <input
                        type="text"
                        value={userName}
                        onChange={(e) => setUserName(e.target.value)}
                        placeholder="Your name"
                        autoFocus
                    />

                    {error && <div className="error-message">{error}</div>}

                    <button type="submit" disabled={isSubmitting}>
                        {isSubmitting ? 'Joining...' : 'Join Room'}
                    </button>
                </form>
            </div>
        </div>
    );
};

export default RoomAccessModal;