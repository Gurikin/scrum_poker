import React, { useEffect, useState } from 'react';
import { greet } from '../api/greetApi';
import { createRoom } from '../api/roomApi';
import Modal from '../components/common/Modal';
import Spinner from '../components/common/Spinner';
import { useNavigate } from 'react-router-dom';

const HomePage = () => {
  const [showModal, setShowModal] = useState(false);
  const [userName, setUserName] = useState('');
  const [isLoading, setIsLoading] = useState('');

  useEffect(() => {
    console.log('i fire once');
    // Send greet request on first load
    greet();
  }, []);

  const navigate = useNavigate();

  const handleCreateRoom = async () => {
    setIsLoading(true);
    try {
      localStorage.setItem('scrumPokerUserName', userName);
      const roomData = await createRoom(userName);
      navigate(`/room/${roomData.room_id}`);
    } catch (error) {
      console.error('Error creating room:', error);
      setIsLoading(false);
    }
  };

  return (
    <div className="mat-app-background">
      <div className="app-loading">
        <div className="entry">
          <h1>Set up your planning poker in seconds and start estimating story points in scrum poker now.</h1>
          <p>Welcome to Scrum Poker Online</p>
          <button onClick={() => setShowModal(true)}>Create Room</button>
        </div>
      </div>

      {showModal && (
        <Modal onClose={() => setShowModal(false)}>
          <h3>Create New Room</h3>
          <input
            type="text"
            value={userName}
            onChange={(e) => setUserName(e.target.value)}
            placeholder="Enter your name"
          />
          <div className="modal-actions">
            <button onClick={() => setShowModal(false)}>Cancel</button>
            <button onClick={handleCreateRoom} disabled={!userName || isLoading}>
              {isLoading ? <Spinner size="small" /> : 'Create Room'}
            </button>
          </div>
        </Modal>
      )}
    </div>
  );
};

export default HomePage;